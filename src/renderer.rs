use std::fmt::Write;

use crate::error::{MdForgeError, Result};
use crate::models::Segment;
use crate::tokenizer::Tokenizer;

pub fn render_toc(segments: &[Segment]) -> String {
    let mut output = String::from("## Table of Contents\n\n");
    let mut seen = std::collections::HashSet::new();

    for segment in segments {
        let source = segment.source_path.to_string_lossy().into_owned();

        if seen.insert(source.clone()) {
            writeln!(output, "- {source}").expect("writing to String must succeed");
        }
    }

    output.push('\n');
    output
}

pub fn content_aware_filename(output_prefix: &str, title: &str, part_index: usize) -> String {
    let slug = title
        .split_whitespace()
        .map(|word| {
            if word.chars().all(|character| character.is_ascii_uppercase()) {
                word.to_owned()
            } else {
                word.to_ascii_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
        .collect::<String>();

    let slug = if slug.is_empty() {
        "output".to_owned()
    } else {
        slug
    };

    format!("{output_prefix}_part_{part_index:03}_{slug}.md")
}

pub fn normalize_segment_metadata(segments: &mut [Segment]) {
    let count = segments.len();

    for (index, segment) in segments.iter_mut().enumerate() {
        segment.segment_index = index + 1;
        segment.segment_count = count;
    }
}

pub fn validate_rendered_token_limit(
    rendered: &str,
    token_limit: usize,
    tokenizer: &Tokenizer,
) -> Result<usize> {
    let actual = tokenizer.count(rendered);

    if actual > token_limit {
        return Err(MdForgeError::TokenLimitExceeded {
            actual,
            limit: token_limit,
        });
    }

    Ok(actual)
}

pub fn render_part(title: &str, source_texts: &[(&str, &str)], segments: &[Segment]) -> String {
    let mut output = String::new();

    writeln!(output, "# {title}").expect("writing to String must succeed");
    writeln!(output).expect("writing to String must succeed");

    output.push_str(&render_toc(segments));

    for segment in segments {
        let source_path = segment.source_path.to_string_lossy();

        writeln!(output, "## Source: {source_path}").expect("writing to String must succeed");

        writeln!(
            output,
            "<!-- segment: {}/{} -->",
            segment.segment_index, segment.segment_count
        )
        .expect("writing to String must succeed");

        writeln!(output).expect("writing to String must succeed");

        if let Some((_, text)) = source_texts.iter().find(|(path, _)| *path == source_path) {
            output.push_str(&text[segment.source_range.clone()]);

            if !output.ends_with('\n') {
                output.push('\n');
            }
        }

        output.push('\n');
    }

    output
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn segment(path: &str, start: usize, end: usize, index: usize, count: usize) -> Segment {
        Segment {
            source_path: PathBuf::from(path),
            source_range: start..end,
            token_count: 0,
            segment_index: index,
            segment_count: count,
        }
    }

    #[test]
    fn renders_toc_in_source_order() {
        let segments = vec![
            segment("docs/a.md", 0, 1, 1, 3),
            segment("docs/b.md", 0, 1, 2, 3),
            segment("docs/c.md", 0, 1, 3, 3),
        ];

        let toc = render_toc(&segments);

        let a = toc.find("docs/a.md").unwrap();
        let b = toc.find("docs/b.md").unwrap();
        let c = toc.find("docs/c.md").unwrap();

        assert!(a < b && b < c);
    }

    #[test]
    fn toc_deduplicates_repeated_source_paths() {
        let segments = vec![
            segment("docs/a.md", 0, 1, 1, 2),
            segment("docs/a.md", 1, 2, 2, 2),
        ];

        let toc = render_toc(&segments);

        assert_eq!(toc.matches("docs/a.md").count(), 1);
    }

    #[test]
    fn generates_content_aware_filename() {
        let filename = content_aware_filename("merged", "API Reference", 2);

        assert_eq!(filename, "merged_part_002_API-reference.md");
    }

    #[test]
    fn normalizes_segment_index_and_count() {
        let mut segments = vec![
            segment("a.md", 0, 1, 99, 99),
            segment("b.md", 0, 1, 99, 99),
            segment("c.md", 0, 1, 99, 99),
        ];

        normalize_segment_metadata(&mut segments);

        assert_eq!(segments[0].segment_index, 1);
        assert_eq!(segments[1].segment_index, 2);
        assert_eq!(segments[2].segment_index, 3);

        assert!(segments.iter().all(|segment| segment.segment_count == 3));
    }

    #[test]
    fn validates_rendered_output_within_limit() {
        let tokenizer = Tokenizer::new("o200k_base").unwrap();
        let rendered = "# Title\n\nhello\n";
        let actual = tokenizer.count(rendered);

        let result = validate_rendered_token_limit(rendered, actual, &tokenizer);

        assert_eq!(result.unwrap(), actual);
    }

    #[test]
    fn rejects_rendered_output_over_limit() {
        let tokenizer = Tokenizer::new("o200k_base").unwrap();
        let rendered = "# Title\n\nhello world\n";
        let actual = tokenizer.count(rendered);

        let result = validate_rendered_token_limit(rendered, actual - 1, &tokenizer);

        assert!(matches!(
            result,
            Err(MdForgeError::TokenLimitExceeded {
                actual: observed,
                limit,
            }) if observed == actual && limit == actual - 1
        ));
    }

    #[test]
    fn rendered_part_contains_table_of_contents() {
        let source = "hello";
        let segments = vec![segment("docs/a.md", 0, 5, 1, 1)];

        let output = render_part("Merged Markdown", &[("docs/a.md", source)], &segments);

        assert!(output.contains("## Table of Contents"));
        assert!(output.contains("- docs/a.md"));

        let toc = output.find("## Table of Contents").unwrap();
        let source_heading = output.find("## Source: docs/a.md").unwrap();

        assert!(toc < source_heading);
    }

    #[test]
    fn renders_generic_title() {
        let output = render_part("Merged Markdown", &[], &[]);

        assert!(output.starts_with("# Merged Markdown\n"));
    }

    #[test]
    fn renders_source_path_metadata() {
        let source = "hello";
        let segments = vec![segment("docs/a.md", 0, 5, 1, 1)];

        let output = render_part("Merged Markdown", &[("docs/a.md", source)], &segments);

        assert!(output.contains("## Source: docs/a.md"));
    }

    #[test]
    fn renders_segment_metadata() {
        let source = "hello";
        let segments = vec![segment("docs/a.md", 0, 5, 2, 3)];

        let output = render_part("Merged Markdown", &[("docs/a.md", source)], &segments);

        assert!(output.contains("<!-- segment: 2/3 -->"));
    }

    #[test]
    fn renders_segment_content() {
        let source = "alpha beta gamma";
        let segments = vec![segment("docs/a.md", 6, 10, 1, 1)];

        let output = render_part("Merged Markdown", &[("docs/a.md", source)], &segments);

        assert!(output.contains("beta"));
    }

    #[test]
    fn preserves_segment_order() {
        let source_a = "first";
        let source_b = "second";

        let segments = vec![segment("a.md", 0, 5, 1, 1), segment("b.md", 0, 6, 1, 1)];

        let output = render_part(
            "Merged Markdown",
            &[("a.md", source_a), ("b.md", source_b)],
            &segments,
        );

        let first = output.find("first").unwrap();
        let second = output.find("second").unwrap();

        assert!(first < second);
    }
}
