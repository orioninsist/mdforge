use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;

use crate::error::Result;

pub fn write_atomic(path: &Path, content: &str) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));

    fs::create_dir_all(parent)?;

    let mut temporary = NamedTempFile::new_in(parent)?;
    temporary.write_all(content.as_bytes())?;
    temporary.flush()?;

    temporary.persist(path).map_err(|error| error.error)?;

    Ok(())
}

pub fn remove_generated_parts(output_dir: &Path, output_prefix: &str) -> Result<Vec<PathBuf>> {
    if !output_dir.exists() {
        return Ok(Vec::new());
    }

    let mut removed = Vec::new();

    for entry in fs::read_dir(output_dir)? {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        let matches_prefix = name.starts_with(&format!("{output_prefix}_part_"));

        let matches_extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("md"));

        if matches_prefix && matches_extension {
            fs::remove_file(&path)?;
            removed.push(path);
        }
    }

    removed.sort();

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn writes_file_atomically() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("output.md");

        write_atomic(&path, "hello").unwrap();

        assert_eq!(fs::read_to_string(path).unwrap(), "hello");
    }

    #[test]
    fn atomic_write_replaces_existing_file() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("output.md");

        fs::write(&path, "old").unwrap();
        write_atomic(&path, "new").unwrap();

        assert_eq!(fs::read_to_string(path).unwrap(), "new");
    }

    #[test]
    fn removes_only_matching_generated_parts() {
        let temp = tempdir().unwrap();

        fs::write(temp.path().join("merged_part_001.md"), "").unwrap();
        fs::write(temp.path().join("merged_part_002.md"), "").unwrap();
        fs::write(temp.path().join("other_part_001.md"), "").unwrap();
        fs::write(temp.path().join("merged_notes.md"), "").unwrap();

        let removed = remove_generated_parts(temp.path(), "merged").unwrap();

        assert_eq!(removed.len(), 2);
        assert!(!temp.path().join("merged_part_001.md").exists());
        assert!(!temp.path().join("merged_part_002.md").exists());
        assert!(temp.path().join("other_part_001.md").exists());
        assert!(temp.path().join("merged_notes.md").exists());
    }

    #[test]
    fn missing_output_directory_is_not_an_error() {
        let temp = tempdir().unwrap();
        let missing = temp.path().join("missing");

        let removed = remove_generated_parts(&missing, "merged").unwrap();

        assert!(removed.is_empty());
    }
}
