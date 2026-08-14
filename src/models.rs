use std::ops::Range;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceDocument {
    pub path: PathBuf,
    pub text: String,
    pub char_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Heading,
    Paragraph,
    FencedCode,
    List,
    Table,
    Blockquote,
    ThematicBreak,
    RawWhitespace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticBlock {
    pub kind: BlockKind,
    pub source_range: Range<usize>,
    pub token_count: usize,
    pub cumulative_token_end: usize,
}

impl SemanticBlock {
    pub fn byte_len(&self) -> usize {
        self.source_range.end - self.source_range.start
    }

    pub fn is_unsplittable(&self) -> bool {
        matches!(self.kind, BlockKind::FencedCode | BlockKind::Table)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDocument {
    pub source: SourceDocument,
    pub blocks: Vec<SemanticBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub source_path: PathBuf,
    pub source_range: Range<usize>,
    pub token_count: usize,
    pub segment_index: usize,
    pub segment_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputPart {
    pub index: usize,
    pub segments: Vec<Segment>,
    pub rendered_text: String,
    pub token_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fenced_code_is_unsplittable() {
        let block = SemanticBlock {
            kind: BlockKind::FencedCode,
            source_range: 0..10,
            token_count: 5,
            cumulative_token_end: 5,
        };

        assert!(block.is_unsplittable());
    }

    #[test]
    fn paragraph_is_splittable() {
        let block = SemanticBlock {
            kind: BlockKind::Paragraph,
            source_range: 0..10,
            token_count: 5,
            cumulative_token_end: 5,
        };

        assert!(!block.is_unsplittable());
    }

    #[test]
    fn byte_len_uses_source_range() {
        let block = SemanticBlock {
            kind: BlockKind::Paragraph,
            source_range: 4..14,
            token_count: 3,
            cumulative_token_end: 3,
        };

        assert_eq!(block.byte_len(), 10);
    }
}
