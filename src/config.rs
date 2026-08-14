use crate::error::{MdForgeError, Result};

pub const DEFAULT_TOKEN_LIMIT: usize = 100_000;
pub const DEFAULT_TOKENIZER_ENCODING: &str = "o200k_base";
pub const DEFAULT_OUTPUT_PREFIX: &str = "merged";
pub const DEFAULT_TOC_RESERVE: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub token_limit: usize,
    pub tokenizer_encoding: String,
    pub output_prefix: String,
    pub toc_reserve: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            token_limit: DEFAULT_TOKEN_LIMIT,
            tokenizer_encoding: DEFAULT_TOKENIZER_ENCODING.to_owned(),
            output_prefix: DEFAULT_OUTPUT_PREFIX.to_owned(),
            toc_reserve: DEFAULT_TOC_RESERVE,
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.token_limit == 0 {
            return Err(MdForgeError::InvalidConfig(
                "token limit must be greater than zero".to_owned(),
            ));
        }

        if self.toc_reserve >= self.token_limit {
            return Err(MdForgeError::InvalidConfig(
                "toc reserve must be smaller than token limit".to_owned(),
            ));
        }

        if self.output_prefix.trim().is_empty() {
            return Err(MdForgeError::InvalidConfig(
                "output prefix must not be empty".to_owned(),
            ));
        }

        Ok(())
    }

    pub fn content_token_budget(&self) -> usize {
        self.token_limit - self.toc_reserve
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(Config::default().validate().is_ok());
    }

    #[test]
    fn zero_token_limit_is_invalid() {
        let config = Config {
            token_limit: 0,
            ..Config::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn toc_reserve_must_be_smaller_than_token_limit() {
        let config = Config {
            token_limit: 100,
            toc_reserve: 100,
            ..Config::default()
        };

        assert!(config.validate().is_err());
    }
}
