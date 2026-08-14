use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

use crate::error::Result;

const IGNORED_DIRS: &[&str] = &[".git", ".venv", "node_modules", "logs", "target"];

pub fn discover_markdown_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(should_descend)
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| is_markdown_file(path))
        .collect::<Vec<_>>();

    files.sort_by(|left, right| natural_path_cmp(left, right));

    Ok(files)
}

fn should_descend(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }

    if entry.file_type().is_symlink() {
        return false;
    }

    if !entry.file_type().is_dir() {
        return true;
    }

    let name = entry.file_name().to_string_lossy();

    !IGNORED_DIRS
        .iter()
        .any(|ignored| name.eq_ignore_ascii_case(ignored))
}

fn is_markdown_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
}

fn natural_path_cmp(left: &Path, right: &Path) -> Ordering {
    natural_cmp(
        &left.to_string_lossy().to_lowercase(),
        &right.to_string_lossy().to_lowercase(),
    )
}

fn natural_cmp(left: &str, right: &str) -> Ordering {
    let mut left_chars = left.chars().peekable();
    let mut right_chars = right.chars().peekable();

    loop {
        match (left_chars.peek(), right_chars.peek()) {
            (Some(left_char), Some(right_char))
                if left_char.is_ascii_digit() && right_char.is_ascii_digit() =>
            {
                let left_number = consume_number(&mut left_chars);
                let right_number = consume_number(&mut right_chars);

                match left_number.cmp(&right_number) {
                    Ordering::Equal => {}
                    ordering => return ordering,
                }
            }
            (Some(_), Some(_)) => {
                let left_char = left_chars.next().expect("peeked character must exist");
                let right_char = right_chars.next().expect("peeked character must exist");

                match left_char.cmp(&right_char) {
                    Ordering::Equal => {}
                    ordering => return ordering,
                }
            }
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}

fn consume_number<I>(chars: &mut std::iter::Peekable<I>) -> u128
where
    I: Iterator<Item = char>,
{
    let mut value = 0_u128;

    while let Some(character) = chars.peek().copied() {
        if !character.is_ascii_digit() {
            break;
        }

        chars.next();

        value = value
            .saturating_mul(10)
            .saturating_add(u128::from(character as u8 - b'0'));
    }

    value
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn discovers_markdown_recursively_in_natural_order() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("docs/part10.md"), "").unwrap();
        fs::write(root.join("docs/part2.md"), "").unwrap();
        fs::write(root.join("docs/part1.markdown"), "").unwrap();
        fs::write(root.join("docs/ignore.txt"), "").unwrap();

        let files = discover_markdown_files(root).unwrap();

        let names = files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect::<Vec<_>>();

        assert_eq!(names, vec!["part1.markdown", "part2.md", "part10.md"]);
    }

    #[test]
    fn ignores_configured_directories() {
        let temp = tempdir().unwrap();
        let root = temp.path();

        for ignored in IGNORED_DIRS {
            fs::create_dir_all(root.join(ignored)).unwrap();
            fs::write(root.join(ignored).join("hidden.md"), "").unwrap();
        }

        fs::write(root.join("visible.md"), "").unwrap();

        let files = discover_markdown_files(root).unwrap();

        assert_eq!(files, vec![root.join("visible.md")]);
    }

    #[cfg(unix)]
    #[test]
    fn skips_symlinked_directories() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let root = temp.path();

        fs::create_dir_all(root.join("real")).unwrap();
        fs::write(root.join("real/source.md"), "").unwrap();

        symlink(root.join("real"), root.join("linked")).unwrap();

        let files = discover_markdown_files(root).unwrap();

        assert_eq!(files, vec![root.join("real/source.md")]);
    }
}
