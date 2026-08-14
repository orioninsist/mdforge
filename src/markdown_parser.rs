use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::models::{BlockKind, SemanticBlock};

pub fn parse_semantic_blocks(text: &str) -> Vec<SemanticBlock> {
    let parser = Parser::new_ext(text, Options::ENABLE_TABLES).into_offset_iter();

    let mut blocks = Vec::new();
    let mut active: Option<(BlockKind, usize)> = None;

    for (event, range) in parser {
        match event {
            Event::Start(tag) => {
                if active.is_none()
                    && let Some(kind) = block_kind_from_start(&tag)
                {
                    active = Some((kind, range.start));
                }
            }
            Event::End(tag) => {
                if let Some((kind, start)) = active
                    && block_matches_end(kind, &tag)
                {
                    blocks.push(SemanticBlock {
                        kind,
                        source_range: start..range.end,
                        token_count: 0,
                        cumulative_token_end: 0,
                    });

                    active = None;
                }
            }
            Event::Rule if active.is_none() => {
                blocks.push(SemanticBlock {
                    kind: BlockKind::ThematicBreak,
                    source_range: range,
                    token_count: 0,
                    cumulative_token_end: 0,
                });
            }
            _ => {}
        }
    }

    blocks
}

fn block_kind_from_start(tag: &Tag<'_>) -> Option<BlockKind> {
    match tag {
        Tag::Heading { .. } => Some(BlockKind::Heading),
        Tag::Paragraph => Some(BlockKind::Paragraph),
        Tag::CodeBlock(CodeBlockKind::Fenced(_)) => Some(BlockKind::FencedCode),
        Tag::List(_) => Some(BlockKind::List),
        Tag::BlockQuote(_) => Some(BlockKind::Blockquote),
        Tag::Table(_) => Some(BlockKind::Table),
        _ => None,
    }
}

fn block_matches_end(kind: BlockKind, tag: &TagEnd) -> bool {
    matches!(
        (kind, tag),
        (BlockKind::Heading, TagEnd::Heading(_))
            | (BlockKind::Paragraph, TagEnd::Paragraph)
            | (BlockKind::FencedCode, TagEnd::CodeBlock)
            | (BlockKind::List, TagEnd::List(_))
            | (BlockKind::Blockquote, TagEnd::BlockQuote(_))
            | (BlockKind::Table, TagEnd::Table)
    )
}

pub fn fill_raw_whitespace_gaps(text: &str, blocks: Vec<SemanticBlock>) -> Vec<SemanticBlock> {
    let mut completed = Vec::with_capacity(blocks.len() * 2 + 1);
    let mut cursor = 0usize;

    for block in blocks {
        if cursor < block.source_range.start {
            let gap = cursor..block.source_range.start;

            if text[gap.clone()].chars().all(char::is_whitespace) {
                completed.push(SemanticBlock {
                    kind: BlockKind::RawWhitespace,
                    source_range: gap,
                    token_count: 0,
                    cumulative_token_end: 0,
                });
            }
        }

        cursor = block.source_range.end;
        completed.push(block);
    }

    if cursor < text.len() {
        let gap = cursor..text.len();

        if text[gap.clone()].chars().all(char::is_whitespace) {
            completed.push(SemanticBlock {
                kind: BlockKind::RawWhitespace,
                source_range: gap,
                token_count: 0,
                cumulative_token_end: 0,
            });
        }
    }

    completed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_table_as_single_block() {
        let text = "| A | B |\n|---|---|\n| 1 | 2 |\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Table);
        assert_eq!(
            &text[blocks[0].source_range.clone()],
            "| A | B |\n|---|---|\n| 1 | 2 |\n"
        );
    }

    #[test]
    fn reconstructs_raw_whitespace_gaps() {
        let text = "# Title\n\nParagraph.\n";

        let blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

        assert_eq!(
            blocks.iter().map(|block| block.kind).collect::<Vec<_>>(),
            vec![
                BlockKind::Heading,
                BlockKind::RawWhitespace,
                BlockKind::Paragraph,
            ]
        );

        assert_eq!(&text[blocks[1].source_range.clone()], "\n");
    }

    #[test]
    fn reconstructed_ranges_cover_source_exactly_once() {
        let text = "# Title\n\nParagraph.\n\n```text\ncode\n```\n";

        let blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

        let reconstructed = blocks
            .iter()
            .map(|block| &text[block.source_range.clone()])
            .collect::<String>();

        assert_eq!(reconstructed, text);

        assert!(
            blocks
                .windows(2)
                .all(|pair| { pair[0].source_range.end == pair[1].source_range.start })
        );
    }

    #[test]
    fn detects_heading_and_preserves_source_range() {
        let text = "# Heading\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Heading);
        assert_eq!(&text[blocks[0].source_range.clone()], "# Heading\n");
    }

    #[test]
    fn detects_paragraph() {
        let text = "Hello world.\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Paragraph);
        assert_eq!(&text[blocks[0].source_range.clone()], "Hello world.\n");
    }

    #[test]
    fn detects_fenced_code_as_single_block() {
        let text = "```rust\nfn main() {}\n```\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::FencedCode);
        assert_eq!(
            &text[blocks[0].source_range.clone()],
            "```rust\nfn main() {}\n```"
        );
    }

    #[test]
    fn detects_list_as_single_outer_block() {
        let text = "- one\n- two\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::List);
        assert_eq!(&text[blocks[0].source_range.clone()], "- one\n- two\n");
    }

    #[test]
    fn detects_blockquote_as_single_outer_block() {
        let text = "> first\n> second\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::Blockquote);
        assert_eq!(&text[blocks[0].source_range.clone()], "> first\n> second\n");
    }

    #[test]
    fn detects_thematic_break() {
        let text = "---\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].kind, BlockKind::ThematicBreak);
        assert_eq!(&text[blocks[0].source_range.clone()], "---\n");
    }

    #[test]
    fn preserves_block_source_order() {
        let text = "# Title\n\nParagraph.\n\n```text\ncode\n```\n";

        let blocks = parse_semantic_blocks(text);

        assert_eq!(
            blocks.iter().map(|block| block.kind).collect::<Vec<_>>(),
            vec![
                BlockKind::Heading,
                BlockKind::Paragraph,
                BlockKind::FencedCode,
            ]
        );

        assert!(
            blocks
                .windows(2)
                .all(|pair| { pair[0].source_range.start < pair[1].source_range.start })
        );
    }
}
