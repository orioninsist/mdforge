pub fn clean_markdown(input: &str) -> String {
    let without_base64 = remove_base64_images(input);
    let without_comments = remove_html_comments(&without_base64);
    let without_tags = remove_orphan_html_tags(&without_comments);
    let without_controls = remove_control_characters(&without_tags);

    normalize_whitespace(&without_controls)
}

pub fn remove_orphan_html_tags(input: &str) -> String {
    let tag = regex::Regex::new(r#"(?is)</?[a-z][a-z0-9:-]*(?:\s+[^<>]*?)?/?>"#)
        .expect("html tag regex must compile");

    tag.replace_all(input, "").into_owned()
}

pub fn remove_base64_images(input: &str) -> String {
    let markdown = regex::Regex::new(r#"!\[([^\]]*)\]\(\s*data:image/[^;\s]+;base64,[^)]+\)"#)
        .expect("base64 markdown image regex must compile");

    let html = regex::Regex::new(
        r#"(?is)<img\b[^>]*\bsrc\s*=\s*["']data:image/[^;"']+;base64,[^"']*["'][^>]*>"#,
    )
    .expect("base64 html image regex must compile");

    let without_markdown = markdown.replace_all(input, "$1");

    html.replace_all(&without_markdown, "").into_owned()
}

pub fn remove_control_characters(input: &str) -> String {
    input
        .chars()
        .filter(|character| !character.is_control() || matches!(character, '\n' | '\r' | '\t'))
        .collect()
}

pub fn remove_html_comments(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find("<!--") {
        output.push_str(&rest[..start]);

        let comment = &rest[start + 4..];

        match comment.find("-->") {
            Some(end) => {
                rest = &comment[end + 3..];
            }
            None => {
                return output;
            }
        }
    }

    output.push_str(rest);
    output
}

pub fn normalize_whitespace(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");

    let mut output = String::with_capacity(normalized.len());
    let mut blank_run = 0usize;

    for line in normalized.lines() {
        let trimmed = line.trim_end();

        if trimmed.is_empty() {
            blank_run += 1;

            if blank_run <= 2 {
                output.push('\n');
            }

            continue;
        }

        blank_run = 0;
        output.push_str(trimmed);
        output.push('\n');
    }

    if !normalized.ends_with('\n') {
        output.pop();
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleaning_pipeline_is_deterministic() {
        let input = "A\r\n<!-- hidden -->\r\n<img src=\"data:image/png;base64,QUJDRA==\">\r\n<div>B</div>\u{0007}\r\n\r\n\r\nC   ";

        let first = clean_markdown(input);
        let second = clean_markdown(&first);

        assert_eq!(first, second);
    }

    #[test]
    fn cleaning_pipeline_applies_all_cleanup_stages() {
        let input = "A\r\n<!-- hidden -->\r\n<div>B</div>\u{0007}\r\n\r\n\r\nC   ";

        assert_eq!(clean_markdown(input), "A\n\nB\n\n\nC");
    }

    #[test]
    fn removes_simple_html_tags() {
        let input = "<div>Hello</div>";

        assert_eq!(remove_orphan_html_tags(input), "Hello");
    }

    #[test]
    fn removes_html_tags_with_attributes() {
        let input = r#"<span class="note" data-x="1">Text</span>"#;

        assert_eq!(remove_orphan_html_tags(input), "Text");
    }

    #[test]
    fn preserves_angle_bracket_text_that_is_not_html() {
        let input = "1 < 2 and 3 > 2";

        assert_eq!(remove_orphan_html_tags(input), input);
    }

    #[test]
    fn preserves_markdown_autolink() {
        let input = "<https://example.com>";

        assert_eq!(remove_orphan_html_tags(input), input);
    }

    #[test]
    fn removes_markdown_base64_image_and_preserves_alt_text() {
        let input = "before ![diagram](data:image/png;base64,QUJDRA==) after";

        assert_eq!(remove_base64_images(input), "before diagram after");
    }

    #[test]
    fn removes_html_base64_image() {
        let input = r#"before <img alt="x" src="data:image/png;base64,QUJDRA==" width="10"> after"#;

        assert_eq!(remove_base64_images(input), "before  after");
    }

    #[test]
    fn preserves_normal_markdown_image() {
        let input = "![diagram](images/diagram.png)";

        assert_eq!(remove_base64_images(input), input);
    }

    #[test]
    fn preserves_normal_html_image() {
        let input = r#"<img src="images/diagram.png" alt="diagram">"#;

        assert_eq!(remove_base64_images(input), input);
    }

    #[test]
    fn removes_control_characters() {
        let input = "a\u{0000}b\u{0007}c\n\tz";

        assert_eq!(remove_control_characters(input), "abc\n\tz");
    }

    #[test]
    fn removes_html_comments() {
        let input = "before <!-- hidden --> after";

        assert_eq!(remove_html_comments(input), "before  after");
    }

    #[test]
    fn removes_multiline_html_comments() {
        let input = "a\n<!-- first\nsecond -->\nb";

        assert_eq!(remove_html_comments(input), "a\n\nb");
    }

    #[test]
    fn removes_unclosed_html_comment_to_eof() {
        let input = "visible<!-- hidden";

        assert_eq!(remove_html_comments(input), "visible");
    }

    #[test]
    fn normalizes_crlf_and_cr() {
        let input = "a\r\nb\rc\n";

        assert_eq!(normalize_whitespace(input), "a\nb\nc\n");
    }

    #[test]
    fn removes_trailing_whitespace() {
        let input = "alpha   \nbeta\t\t\n";

        assert_eq!(normalize_whitespace(input), "alpha\nbeta\n");
    }

    #[test]
    fn collapses_excess_blank_lines() {
        let input = "a\n\n\n\n\nb\n";

        assert_eq!(normalize_whitespace(input), "a\n\n\nb\n");
    }

    #[test]
    fn preserves_missing_final_newline() {
        let input = "alpha\nbeta";

        assert_eq!(normalize_whitespace(input), "alpha\nbeta");
    }

    #[test]
    fn preserves_existing_final_newline() {
        let input = "alpha\nbeta\n";

        assert_eq!(normalize_whitespace(input), "alpha\nbeta\n");
    }
}
