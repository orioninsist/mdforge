use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MdForgeError {
    #[error("failed to read source file: {path}")]
    ReadSource {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("unsupported tokenizer encoding: {0}")]
    UnsupportedEncoding(String),

    #[error("oversized fenced code block exceeds token limit")]
    OversizedFencedCode,

    #[error("oversized table exceeds token limit")]
    OversizedTable,

    #[error("rendered output exceeds token limit: {actual} > {limit}")]
    TokenLimitExceeded { actual: usize, limit: usize },

    #[error("invalid configuration: {0}")]
    InvalidConfig(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, MdForgeError>;
