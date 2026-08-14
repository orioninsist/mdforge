use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub tokenizer: String,
    pub token_limit: usize,
    pub sources: Vec<ManifestSource>,
    pub outputs: Vec<ManifestOutput>,
    pub source_to_output: BTreeMap<String, Vec<String>>,
    pub statistics: ManifestStatistics,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestSource {
    pub path: String,
    pub character_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestOutput {
    pub path: String,
    pub sha256: String,
    pub token_count: usize,
    pub character_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ManifestStatistics {
    pub source_count: usize,
    pub output_count: usize,
    pub source_characters: usize,
    pub output_characters: usize,
    pub output_tokens: usize,
    pub warning_count: usize,
}

pub fn sha256_hex(content: &[u8]) -> String {
    let digest = Sha256::digest(content);

    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn serialize_manifest(manifest: &Manifest) -> serde_json::Result<String> {
    serde_json::to_string_pretty(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_stable_sha256() {
        assert_eq!(
            sha256_hex(b"hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn serializes_manifest_as_json() {
        let manifest = Manifest {
            tokenizer: "o200k_base".to_owned(),
            token_limit: 100_000,
            sources: vec![],
            outputs: vec![],
            source_to_output: BTreeMap::new(),
            statistics: ManifestStatistics::default(),
        };

        let json = serialize_manifest(&manifest).unwrap();

        assert!(json.contains("\"tokenizer\": \"o200k_base\""));
        assert!(json.contains("\"token_limit\": 100000"));
    }

    #[test]
    fn preserves_source_to_output_mapping() {
        let mut mapping = BTreeMap::new();
        mapping.insert(
            "docs/a.md".to_owned(),
            vec!["merged_part_001.md".to_owned()],
        );

        let manifest = Manifest {
            tokenizer: "o200k_base".to_owned(),
            token_limit: 100,
            sources: vec![],
            outputs: vec![],
            source_to_output: mapping,
            statistics: ManifestStatistics::default(),
        };

        assert_eq!(
            manifest.source_to_output["docs/a.md"],
            vec!["merged_part_001.md"]
        );
    }
}
