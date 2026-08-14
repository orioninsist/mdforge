use tiktoken_rs::{CoreBPE, cl100k_base, o200k_base, p50k_base, p50k_edit, r50k_base};

use crate::error::{MdForgeError, Result};
use crate::models::SemanticBlock;

pub fn annotate_block_tokens(text: &str, blocks: &mut [SemanticBlock], tokenizer: &Tokenizer) {
    let mut cumulative = 0usize;

    for block in blocks {
        let slice = &text[block.source_range.clone()];
        let count = tokenizer.count(slice);

        cumulative += count;
        block.token_count = count;
        block.cumulative_token_end = cumulative;
    }
}

pub struct Tokenizer {
    encoding: String,
    bpe: CoreBPE,
}

impl Tokenizer {
    pub fn new(encoding: &str) -> Result<Self> {
        let bpe = match encoding {
            "o200k_base" => o200k_base(),
            "cl100k_base" => cl100k_base(),
            "p50k_base" => p50k_base(),
            "p50k_edit" => p50k_edit(),
            "r50k_base" | "gpt2" => r50k_base(),
            unsupported => {
                return Err(MdForgeError::UnsupportedEncoding(unsupported.to_owned()));
            }
        }
        .map_err(|error| {
            MdForgeError::InvalidConfig(format!(
                "failed to initialize tokenizer {encoding}: {error}"
            ))
        })?;

        Ok(Self {
            encoding: encoding.to_owned(),
            bpe,
        })
    }

    pub fn encoding(&self) -> &str {
        &self.encoding
    }

    pub fn count(&self, text: &str) -> usize {
        self.bpe.encode_ordinary(text).len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn annotates_block_token_counts_and_cumulative_metadata() {
        use crate::models::{BlockKind, SemanticBlock};

        let text = "hello\nworld";
        let tokenizer = Tokenizer::new("o200k_base").unwrap();

        let mut blocks = vec![
            SemanticBlock {
                kind: BlockKind::Paragraph,
                source_range: 0..6,
                token_count: 0,
                cumulative_token_end: 0,
            },
            SemanticBlock {
                kind: BlockKind::Paragraph,
                source_range: 6..11,
                token_count: 0,
                cumulative_token_end: 0,
            },
        ];

        annotate_block_tokens(text, &mut blocks, &tokenizer);

        assert_eq!(blocks[0].token_count, tokenizer.count("hello\n"));
        assert_eq!(blocks[1].token_count, tokenizer.count("world"));

        assert_eq!(blocks[0].cumulative_token_end, blocks[0].token_count);

        assert_eq!(
            blocks[1].cumulative_token_end,
            blocks[0].token_count + blocks[1].token_count
        );
    }

    #[test]
    fn cumulative_metadata_is_monotonic() {
        use crate::markdown_parser::{fill_raw_whitespace_gaps, parse_semantic_blocks};

        let text = "# Title\n\nParagraph.\n\nAnother paragraph.\n";
        let tokenizer = Tokenizer::new("o200k_base").unwrap();

        let mut blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

        annotate_block_tokens(text, &mut blocks, &tokenizer);

        assert!(
            blocks
                .windows(2)
                .all(|pair| pair[0].cumulative_token_end <= pair[1].cumulative_token_end)
        );
    }

    #[test]
    fn creates_default_o200k_tokenizer() {
        let tokenizer = Tokenizer::new("o200k_base").unwrap();

        assert_eq!(tokenizer.encoding(), "o200k_base");
    }

    #[test]
    fn counts_tokens_exactly() {
        let tokenizer = Tokenizer::new("o200k_base").unwrap();

        assert_eq!(tokenizer.count("hello world"), 2);
    }

    #[test]
    fn empty_text_has_zero_tokens() {
        let tokenizer = Tokenizer::new("o200k_base").unwrap();

        assert_eq!(tokenizer.count(""), 0);
    }

    #[test]
    fn supports_configurable_encodings() {
        for encoding in [
            "o200k_base",
            "cl100k_base",
            "p50k_base",
            "p50k_edit",
            "r50k_base",
            "gpt2",
        ] {
            assert!(
                Tokenizer::new(encoding).is_ok(),
                "failed encoding: {encoding}"
            );
        }
    }

    #[test]
    fn rejects_unknown_encoding() {
        let result = Tokenizer::new("unknown_encoding");

        assert!(matches!(
            result,
            Err(MdForgeError::UnsupportedEncoding(encoding))
                if encoding == "unknown_encoding"
        ));
    }
}
