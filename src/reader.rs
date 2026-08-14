use std::fs;
use std::path::Path;

use crate::error::{MdForgeError, Result};
use crate::models::SourceDocument;

const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
const UTF16_LE_BOM: &[u8] = &[0xFF, 0xFE];
const UTF16_BE_BOM: &[u8] = &[0xFE, 0xFF];

pub fn read_source(path: &Path) -> Result<SourceDocument> {
    let bytes = fs::read(path).map_err(|source| MdForgeError::ReadSource {
        path: path.to_path_buf(),
        source,
    })?;

    let text = decode_bytes(&bytes);

    Ok(SourceDocument {
        path: path.to_path_buf(),
        char_count: text.chars().count(),
        text,
    })
}

fn decode_bytes(bytes: &[u8]) -> String {
    if let Some(payload) = bytes.strip_prefix(UTF8_BOM) {
        return String::from_utf8_lossy(payload).into_owned();
    }

    if let Some(payload) = bytes.strip_prefix(UTF16_LE_BOM) {
        return decode_utf16(payload, Endianness::Little);
    }

    if let Some(payload) = bytes.strip_prefix(UTF16_BE_BOM) {
        return decode_utf16(payload, Endianness::Big);
    }

    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }

    decode_cp1252(bytes)
}

#[derive(Debug, Clone, Copy)]
enum Endianness {
    Little,
    Big,
}

fn decode_utf16(bytes: &[u8], endianness: Endianness) -> String {
    let units = bytes.chunks_exact(2).map(|pair| match endianness {
        Endianness::Little => u16::from_le_bytes([pair[0], pair[1]]),
        Endianness::Big => u16::from_be_bytes([pair[0], pair[1]]),
    });

    char::decode_utf16(units)
        .map(|result| result.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

fn decode_cp1252(bytes: &[u8]) -> String {
    bytes.iter().copied().map(cp1252_char).collect::<String>()
}

fn cp1252_char(byte: u8) -> char {
    match byte {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        _ => char::from(byte),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use super::*;

    #[test]
    fn reads_utf8() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("utf8.md");

        fs::write(&path, "Hello, dünya.").unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "Hello, dünya.");
    }

    #[test]
    fn strips_utf8_bom() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("utf8-sig.md");

        fs::write(&path, [UTF8_BOM, b"# Heading"].concat()).unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "# Heading");
    }

    #[test]
    fn reads_utf16_little_endian() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("utf16-le.md");

        let mut bytes = UTF16_LE_BOM.to_vec();

        for unit in "Hello ✓".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }

        fs::write(&path, bytes).unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "Hello ✓");
    }

    #[test]
    fn reads_utf16_big_endian() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("utf16-be.md");

        let mut bytes = UTF16_BE_BOM.to_vec();

        for unit in "Hello ✓".encode_utf16() {
            bytes.extend_from_slice(&unit.to_be_bytes());
        }

        fs::write(&path, bytes).unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "Hello ✓");
    }

    #[test]
    fn falls_back_to_cp1252() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("cp1252.md");

        fs::write(&path, b"Price: \x80 10 \x97 valid").unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "Price: € 10 — valid");
    }

    #[test]
    fn cp1252_fallback_also_covers_latin1_bytes() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("latin1.md");

        fs::write(&path, b"caf\xe9").unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.text, "café");
    }

    #[test]
    fn stores_character_count() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("chars.md");

        fs::write(&path, "A✓é").unwrap();

        let document = read_source(&path).unwrap();

        assert_eq!(document.char_count, 3);
    }
}
