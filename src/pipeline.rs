use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use tracing::info;

use crate::cleaner::clean_markdown;
use crate::config::Config;
use crate::discovery::discover_markdown_files;
use crate::error::Result;
use crate::manifest::{
    Manifest, ManifestOutput, ManifestSource, ManifestStatistics, serialize_manifest, sha256_hex,
};
use crate::markdown_parser::{fill_raw_whitespace_gaps, parse_semantic_blocks};
use crate::models::{ParsedDocument, Segment};
use crate::packer::{PackingUnit, build_segment_packing_units};
use crate::reader::read_source;
use crate::renderer::{
    content_aware_filename, normalize_segment_metadata, render_part, validate_rendered_token_limit,
};
use crate::tokenizer::{Tokenizer, annotate_block_tokens};
use crate::writer::{remove_generated_parts, write_atomic};

pub struct Pipeline {
    config: Config,
    tokenizer: Tokenizer,
}

impl Pipeline {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;

        let tokenizer = Tokenizer::new(&config.tokenizer_encoding)?;

        Ok(Self { config, tokenizer })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }


    fn build_render_safe_parts(
        &self,
        units: &[PackingUnit],
        budget: usize,
    ) -> Vec<Vec<usize>> {
        let mut parts = Vec::new();
        let mut current = Vec::new();
        let mut current_tokens = 0usize;

        for (index, unit) in units.iter().enumerate() {
            let unit_cost = unit.token_count;

            if !current.is_empty()
                && current_tokens + unit_cost > budget
            {
                parts.push(current);
                current = Vec::new();
                current_tokens = 0;
            }

            current.push(index);
            current_tokens += unit_cost;
        }

        if !current.is_empty() {
            parts.push(current);
        }

        parts
    }

    pub fn render_document_parts(&self, documents: &[ParsedDocument]) -> Result<Vec<String>> {
        let mut source_texts = Vec::new();
        let mut segments = Vec::new();

        for document in documents {
            let source_path = document.source.path.to_string_lossy().into_owned();

            source_texts.push((source_path, document.source.text.clone()));

            segments.push(Segment {
                source_path: document.source.path.clone(),
                source_range: 0..document.source.text.len(),
                token_count: self.tokenizer.count(&document.source.text),
                segment_index: 0,
                segment_count: 0,
            });
        }

        info!(segments = segments.len(), "Building packing units started");

        let units = build_segment_packing_units(&segments);

        info!(
            units = units.len(),
            "Building packing units completed"
        );

        let borrowed_sources = source_texts
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect::<Vec<_>>();

        let render_units = |unit_indices: &[usize]| {
            let mut part_segments = unit_indices
                .iter()
                .flat_map(|unit_index| {
                    units[*unit_index]
                        .block_indices
                        .iter()
                        .map(|segment_index| segments[*segment_index].clone())
                })
                .collect::<Vec<_>>();

            normalize_segment_metadata(&mut part_segments);

            render_part("Merged Markdown", &borrowed_sources, &part_segments)
        };

        
        let render_overhead = self.tokenizer.count(
            &render_part(
                "Merged Markdown",
                &borrowed_sources,
                &[],
            ),
        );

        let segment_overhead = self.tokenizer.count(
            &render_part(
                "Merged Markdown",
                &borrowed_sources,
                &segments.iter().take(10).cloned().collect::<Vec<_>>(),
            ),
        )
        .saturating_sub(render_overhead);

        let packing_budget = self
            .config
            .content_token_budget()
            .saturating_sub(render_overhead)
            .saturating_sub(segment_overhead)
            .max(1);

        info!(
            render_overhead,
            segment_overhead,
            packing_budget,
            "Calculated rendering budget"
        );

        let packed_parts = self.build_render_safe_parts(
            &units,
            packing_budget,
        );

        let total_parts = packed_parts.len();

        info!(
            parts = total_parts,
            "Packing completed, starting rendering"
        );

        let rendering = crate::progress::rendering_progress(total_parts as u64);

        let mut outputs = Vec::new();

        for (index, unit_indices) in packed_parts.into_iter().enumerate() {
            info!(
                part = index + 1,
                total = total_parts,
                units = unit_indices.len(),
                "Rendering part"
            );

            let rendered = render_units(&unit_indices);

            info!(
    part = index + 1,
    bytes = rendered.len(),
    "Rendered part size"
);

           validate_rendered_token_limit(&rendered, self.config.token_limit, &self.tokenizer)?;

outputs.push(rendered);
rendering.inc(1);
        }

        Ok(outputs)
    }

    pub fn render_documents(&self, documents: &[ParsedDocument]) -> Result<String> {
        let mut source_texts = Vec::new();
        let mut segments = Vec::new();

        for document in documents {
            let source_path = document.source.path.to_string_lossy().into_owned();

            source_texts.push((source_path.clone(), document.source.text.clone()));

            segments.push(Segment {
                source_path: document.source.path.clone(),
                source_range: 0..document.source.text.len(),
                token_count: self.tokenizer.count(&document.source.text),
                segment_index: 0,
                segment_count: 0,
            });
        }

        normalize_segment_metadata(&mut segments);

        let borrowed_sources = source_texts
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect::<Vec<_>>();

        let rendered = render_part("Merged Markdown", &borrowed_sources, &segments);

        validate_rendered_token_limit(&rendered, self.config.token_limit, &self.tokenizer)?;

        Ok(rendered)
    }

    pub fn write_outputs(
        &self,
        root: &Path,
        documents: &[ParsedDocument],
    ) -> Result<(Vec<PathBuf>, ManifestStatistics)> {
        std::fs::create_dir_all(root)?;
        info!(
            documents = documents.len(),
            "Entering render_document_parts"
        );

        let rendered_parts = self.render_document_parts(documents)?;

        info!("render_document_parts returned");

        info!(
            output_dir = %root.display(),
            rendered_parts = rendered_parts.len(),
            "Rendering completed"
        );

        remove_generated_parts(root, &self.config.output_prefix)?;

        let writing = crate::progress::writing_progress(rendered_parts.len() as u64);

        info!(
            output_dir = %root.display(),
            parts = rendered_parts.len(),
            "Writing output files"
        );

        let mut written_paths = Vec::new();
        let mut outputs = Vec::new();
        let mut source_to_output = BTreeMap::<String, Vec<String>>::new();

        for (index, rendered) in rendered_parts.iter().enumerate() {
            let part_index = index + 1;

            let output_name =
                content_aware_filename(&self.config.output_prefix, "Merged Markdown", part_index);

            let output_path = root.join(&output_name);

            write_atomic(&output_path, rendered)?;

            let token_count = self.tokenizer.count(rendered);

            info!(
                output = %output_path.display(),
                tokens = token_count,
                characters = rendered.chars().count(),
                "Output part written"
            );

            outputs.push(ManifestOutput {
                path: output_name.clone(),
                sha256: sha256_hex(rendered.as_bytes()),
                token_count,
                character_count: rendered.chars().count(),
            });

            for document in documents {
                let source = document.source.path.to_string_lossy().into_owned();

                if rendered.contains(&source) {
                    source_to_output
                        .entry(source)
                        .or_default()
                        .push(output_name.clone());
                }
            }

            written_paths.push(output_path);
            writing.inc(1);
        }

        writing.finish_and_clear();

        let sources = documents
            .iter()
            .map(|document| ManifestSource {
                path: document.source.path.to_string_lossy().into_owned(),
                character_count: document.source.char_count,
            })
            .collect::<Vec<_>>();

        let output_characters = outputs.iter().map(|output| output.character_count).sum();

        let output_tokens = outputs.iter().map(|output| output.token_count).sum();

        let manifest = Manifest {
            tokenizer: self.config.tokenizer_encoding.clone(),
            token_limit: self.config.token_limit,
            sources,
            outputs,
            source_to_output,
            statistics: ManifestStatistics {
                source_count: documents.len(),
                output_count: rendered_parts.len(),
                source_characters: documents
                    .iter()
                    .map(|document| document.source.char_count)
                    .sum(),
                output_characters,
                output_tokens,
                warning_count: 0,
            },
        };

        let manifest_json = serialize_manifest(&manifest)?;
        let manifest_path = root.join("merge_manifest.json");

        write_atomic(&manifest_path, &manifest_json)?;

        info!(
            manifest = %manifest_path.display(),
            outputs = manifest.statistics.output_count,
            tokens = manifest.statistics.output_tokens,
            "Manifest written"
        );

        written_paths.push(manifest_path);

        Ok((written_paths, manifest.statistics))
    }

    pub fn process_input(&self, root: &Path) -> Result<Vec<ParsedDocument>> {
        info!(
            input = %root.display(),
            "Starting markdown processing"
        );

        remove_generated_parts(root, &self.config.output_prefix)?;

        info!(
            output_prefix = %self.config.output_prefix,
            "Removed previous generated outputs"
        );

        self.process_directory(root)
    }

    pub fn process_directory(&self, root: &Path) -> Result<Vec<ParsedDocument>> {
        let paths = discover_markdown_files(root)?;

        info!(
            input = %root.display(),
            discovered_files = paths.len(),
            "Markdown discovery completed"
        );

        let progress = crate::progress::processing_progress(paths.len() as u64);

        let mut documents = Vec::with_capacity(paths.len());

        for path in &paths {
            progress.set_message(format!("Processing | {}", path.display()));

            documents.push(self.process_file(path)?);
            progress.inc(1);
        }

        progress.finish_and_clear();

        info!(
            processed_files = documents.len(),
            "Markdown processing completed"
        );

        Ok(documents)
    }

    pub fn process_file(&self, path: &Path) -> Result<ParsedDocument> {
        let started = Instant::now();

        info!(
            file = %path.display(),
            "Processing file started"
        );
        let mut source = read_source(path)?;

        source.text = clean_markdown(&source.text);
        source.char_count = source.text.chars().count();

        let mut blocks =
            fill_raw_whitespace_gaps(&source.text, parse_semantic_blocks(&source.text));

        annotate_block_tokens(&source.text, &mut blocks, &self.tokenizer);

        info!(
            file = %path.display(),
            elapsed_ms = started.elapsed().as_millis(),
            "Processing file completed"
        );

        Ok(ParsedDocument { source, blocks })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn writes_multiple_parts_and_manifest_statistics() {
        let temp = tempdir().unwrap();

        for index in 0..40 {
            let content = format!(
                "# Document {index}\\n\\nalpha beta gamma delta epsilon\\n"
            );

            fs::write(
                temp.path().join(format!("part_{index}.md")),
                content,
            )
            .unwrap();
        }

        let config = Config {
            token_limit: 220,
            toc_reserve: 100,
            ..Config::default()
        };

        let pipeline = Pipeline::new(config).unwrap();
        let documents = pipeline.process_directory(temp.path()).unwrap();

        let (written, statistics) = pipeline.write_outputs(temp.path(), &documents).unwrap();

        let markdown_outputs = written
            .iter()
            .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
            .count();

        assert!(markdown_outputs > 1);

        let manifest = fs::read_to_string(temp.path().join("merge_manifest.json")).unwrap();

        let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap();

        assert!(statistics.output_count > 1);

        for output in parsed["outputs"].as_array().unwrap() {
            assert!(output["token_count"].as_u64().unwrap() <= 220);
        }
    }

    #[test]
    fn writes_only_to_separate_output_directory() {
        let input = tempdir().unwrap();
        let output_root = tempdir().unwrap();
        let output = output_root.path().join("generated");

        fs::write(input.path().join("source.md"), "# Source\n\nContent.\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let documents = pipeline.process_input(input.path()).unwrap();

        let (written, statistics) = pipeline.write_outputs(&output, &documents).unwrap();

        assert_eq!(statistics.source_count, 1);

        assert!(output.is_dir());
        assert!(output.join("merge_manifest.json").is_file());

        assert!(written.iter().all(|path| path.starts_with(&output)));

        assert!(!input.path().join("merge_manifest.json").exists());

        let generated_in_input = fs::read_dir(input.path())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("merged_part_")
            });

        assert!(!generated_in_input);
    }

    #[test]
    fn writes_output_and_manifest_files() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("a.md"), "# A\n\nAlpha.\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let documents = pipeline.process_directory(temp.path()).unwrap();
        let (written, statistics) = pipeline.write_outputs(temp.path(), &documents).unwrap();

        assert_eq!(written.len(), 2);
        assert_eq!(statistics.output_count, 1);

        assert!(
            written
                .iter()
                .any(|path| path.file_name().unwrap() == "merge_manifest.json")
        );

        let manifest = fs::read_to_string(temp.path().join("merge_manifest.json")).unwrap();

        assert!(manifest.contains("\"source_count\": 1"));
        assert!(manifest.contains("\"output_count\": 1"));
        assert!(manifest.contains("\"sha256\""));
    }

    #[test]
    fn renders_multiple_parts_when_budget_is_small() {
        let temp = tempdir().unwrap();

        for index in 0..40 {
            let content = format!(
                "# Document {index}\\n\\nalpha beta gamma delta epsilon\\n"
            );

            fs::write(
                temp.path().join(format!("part_{index}.md")),
                content,
            )
            .unwrap();
        }

        let config = Config {
            token_limit: 220,
            toc_reserve: 100,
            ..Config::default()
        };

        let pipeline = Pipeline::new(config).unwrap();
        let documents = pipeline.process_directory(temp.path()).unwrap();

        let parts = pipeline.render_document_parts(&documents).unwrap();

        assert!(parts.len() > 1);

        for part in parts {
            assert!(pipeline.tokenizer.count(&part) <= pipeline.config.token_limit);
        }
    }

    #[test]
    fn keeps_heading_with_following_content() {
        let temp = tempdir().unwrap();

        fs::write(
            temp.path().join("a.md"),
            "## Section 1\n\nalpha beta gamma delta\n",
        )
        .unwrap();

        let config = Config {
            token_limit: 220,
            toc_reserve: 100,
            ..Config::default()
        };

        let pipeline = Pipeline::new(config).unwrap();
        let documents = pipeline.process_directory(temp.path()).unwrap();

        let parts = pipeline.render_document_parts(&documents).unwrap();

        assert_eq!(parts.len(), 1);
        assert!(parts[0].contains("## Section 1"));
        assert!(parts[0].contains("alpha beta gamma delta"));
    }

    #[test]
    fn renders_processed_documents() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("a.md"), "# A\n\nAlpha.\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let documents = pipeline.process_directory(temp.path()).unwrap();
        let rendered = pipeline.render_documents(&documents).unwrap();

        assert!(rendered.contains("# Merged Markdown"));
        assert!(rendered.contains("## Table of Contents"));
        assert!(rendered.contains("# A"));
        assert!(rendered.contains("Alpha."));
    }

    #[test]
    fn process_input_removes_previous_generated_outputs_before_discovery() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("source.md"), "# Source\n").unwrap();
        fs::write(
            temp.path().join("merged_part_001_old.md"),
            "# Old generated output\n",
        )
        .unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let documents = pipeline.process_input(temp.path()).unwrap();

        assert_eq!(documents.len(), 1);
        assert_eq!(
            documents[0]
                .source
                .path
                .file_name()
                .unwrap()
                .to_string_lossy(),
            "source.md"
        );

        assert!(!temp.path().join("merged_part_001_old.md").exists());
    }

    #[test]
    fn process_input_delegates_to_directory_processing() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("a.md"), "# A\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let documents = pipeline.process_input(temp.path()).unwrap();

        assert_eq!(documents.len(), 1);
        assert_eq!(
            documents[0]
                .source
                .path
                .file_name()
                .unwrap()
                .to_string_lossy(),
            "a.md"
        );
    }

    #[test]
    fn creates_pipeline_from_valid_config() {
        let pipeline = Pipeline::new(Config::default()).unwrap();

        assert_eq!(pipeline.config().tokenizer_encoding, "o200k_base");
    }

    #[test]
    fn processes_markdown_file_end_to_end() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("doc.md");

        fs::write(&path, "# Title\r\n\r\nParagraph.   \r\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();
        let document = pipeline.process_file(&path).unwrap();

        assert_eq!(document.source.text, "# Title\n\nParagraph.\n");

        assert!(!document.blocks.is_empty());

        assert!(document.blocks.iter().any(|block| block.token_count > 0));
    }

    #[test]
    fn processes_directory_in_discovery_order() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("part10.md"), "# Ten\n").unwrap();
        fs::write(temp.path().join("part2.md"), "# Two\n").unwrap();

        let pipeline = Pipeline::new(Config::default()).unwrap();

        let documents = pipeline.process_directory(temp.path()).unwrap();

        let names = documents
            .iter()
            .map(|document| {
                document
                    .source
                    .path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();

        assert_eq!(names, vec!["part2.md", "part10.md"]);
    }
}
