//! Front matter (TSK-008) and the blank line around inserted Markdown sections, also at file edges (TSK-024).

use ctxm_core::{MarkdownHandler, MergeType};
use ctxm_e2e::combine_text;

const TWO_SECTIONS: &str = "## A\ny\n\n## B\nz\n";

fn merge(existing: &str, fragment: &str) -> String {
    combine_text(
        &MarkdownHandler,
        existing,
        fragment,
        Some(MergeType::MarkdownMerge),
    )
}

fn replace(existing: &str, fragment: &str) -> String {
    combine_text(
        &MarkdownHandler,
        existing,
        fragment,
        Some(MergeType::MarkdownReplace),
    )
}

#[test]
fn real_front_matter_in_a_fragment_is_dropped_and_the_section_merged() {
    let result = merge("## A\nx\n", "---\ntitle: x\n---\n## B\nz\n");
    assert_eq!(result, "## A\nx\n\n## B\nz\n");
}

#[test]
fn a_leading_horizontal_rule_is_not_front_matter_and_nothing_is_dropped() {
    let result = merge("## A\nx\n", "---\n\npreamble text\n\n---\n\n## B\n");
    assert!(result.contains("preamble text"), "{result:?}");
    assert!(result.contains("## B"), "{result:?}");
}

#[test]
fn front_matter_with_a_dots_closer_and_crlf_is_dropped_like_the_parser_does() {
    let result = merge("## A\r\nx\r\n", "---\r\ntitle: x\r\n...\r\n## B\r\nz\r\n");
    assert_eq!(result, "## A\r\nx\r\n\r\n## B\r\nz\r\n");
}

#[test]
fn an_unclosed_opener_is_text_and_survives() {
    let result = merge("## A\nx\n", "---\ntitle: x\n\n## B\nz\n");
    assert!(result.contains("title: x"), "{result:?}");
}

#[test]
fn a_file_without_a_final_break_gets_one_blank_line_before_new_sections() {
    assert_eq!(merge("## A\nx", TWO_SECTIONS), "## A\nx\n\ny\n\n## B\nz\n");
}

#[test]
fn a_one_line_file_without_a_break_gets_one_blank_line() {
    assert_eq!(merge("# T", TWO_SECTIONS), "# T\n\n## A\ny\n\n## B\nz\n");
}

#[test]
fn an_empty_file_becomes_the_fragment() {
    assert_eq!(merge("", TWO_SECTIONS), TWO_SECTIONS);
}

#[test]
fn a_preamble_keeps_its_blank_line_in_an_empty_file() {
    let fragment = "intro\n\n## A\ny\n";
    assert_eq!(merge("", fragment), fragment);
}

#[test]
fn edits_at_one_offset_in_a_crlf_file_ending_in_a_lone_cr_leave_one_blank_line() {
    let result = merge("## A\r\nx\r", "## A\ny\n\n## B\nz\n");
    assert!(!result.contains("\r\r"), "{result:?}");
    assert!(
        !result.replace("\r\n", "").contains('\n'),
        "LF inside CRLF: {result:?}"
    );
    assert_eq!(result.matches("\r\n\r\n## B").count(), 1, "{result:?}");
    assert!(!result.contains("\r\n\r\n\r\n"), "{result:?}");
}

#[test]
fn markdown_replace_follows_the_same_spacing() {
    let result = replace("## A\r\nx\r", "## A\ny\n\n## B\nz\n");
    assert!(
        !result.contains("\r\r") && !result.contains("\r\n\r\n\r\n"),
        "{result:?}"
    );
    assert_eq!(result.matches("\r\n\r\n## B").count(), 1, "{result:?}");
    assert!(
        !result.contains("\nx"),
        "replaced text must be gone: {result:?}"
    );
    assert_eq!(replace("", TWO_SECTIONS), TWO_SECTIONS);
    assert_eq!(replace("# T", TWO_SECTIONS), "# T\n\n## A\ny\n\n## B\nz\n");
}

#[test]
fn a_bom_only_file_is_treated_as_empty_and_keeps_its_bom() {
    let result = merge("\u{feff}", TWO_SECTIONS);
    assert_eq!(result, format!("\u{feff}{TWO_SECTIONS}"));
}

#[test]
fn blank_lines_inside_a_fragment_section_are_neither_lost_nor_doubled() {
    let fragment = "## A\ny\n\n\nmore\n\n\n\nend\n";
    assert_eq!(merge("# T\n", fragment), format!("# T\n\n{fragment}"));
    assert_eq!(replace("# T\n", fragment), format!("# T\n\n{fragment}"));
}

#[test]
fn merging_the_same_fragment_into_an_unrelated_file_changes_only_the_end() {
    let existing = "# T\n\nbody\n\n## C\nc\n";
    let result = merge(existing, "## New\nn\n");
    assert_eq!(result, "# T\n\nbody\n\n## C\nc\n\n## New\nn\n");
}
