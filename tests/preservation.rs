use mdforge::markdown_parser::{fill_raw_whitespace_gaps, parse_semantic_blocks};

#[test]
fn parsed_ranges_reconstruct_source_exactly() {
    let text = "# Title\n\nParagraph one.\n\n```rust\nfn main() {}\n```\n";

    let blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

    let reconstructed = blocks
        .iter()
        .map(|block| &text[block.source_range.clone()])
        .collect::<String>();

    assert_eq!(reconstructed, text);
}

#[test]
fn parsed_ranges_are_contiguous_and_non_overlapping() {
    let text = "# Title\n\nParagraph one.\n\n> quote\n";

    let blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

    assert!(
        blocks
            .windows(2)
            .all(|pair| { pair[0].source_range.end == pair[1].source_range.start })
    );

    assert_eq!(blocks.first().unwrap().source_range.start, 0);

    assert_eq!(blocks.last().unwrap().source_range.end, text.len());
}

#[test]
fn semantic_block_order_is_stable() {
    let text = "# A\n\nFirst.\n\n# B\n\nSecond.\n";

    let blocks = fill_raw_whitespace_gaps(text, parse_semantic_blocks(text));

    assert!(
        blocks
            .windows(2)
            .all(|pair| { pair[0].source_range.start < pair[1].source_range.start })
    );
}
