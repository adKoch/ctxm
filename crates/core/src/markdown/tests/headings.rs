use super::*;

#[test]
fn headings_in_quotes_lists_and_fences_are_not_sections() {
    let text = "# A\n\n> # quoted\n\n- # item\n\n```\n# fenced\n```\n\n## B\n";
    assert_eq!(titles(text), ["A", "B"]);
}

#[test]
fn setext_headings_and_inner_spacing_are_read() {
    let text = "Title  words\n===\n\ntext\n\nSub\n---\n";
    assert_eq!(titles(text), ["Title words", "Sub"]);
}

#[test]
fn front_matter_is_not_a_heading() {
    let text = "---\ntitle: x\n---\n\n# A\n";
    assert_eq!(titles(text), ["A"]);
}

#[test]
fn a_section_ends_where_a_heading_of_the_same_or_higher_level_starts() {
    let outline = Outline::parse("## A\n### B\n## C\n");
    let ends: Vec<_> = outline.sections().iter().map(|s| s.end).collect();
    assert_eq!(ends, [11, 11, 16]);
}

#[test]
fn a_byte_order_mark_does_not_hide_the_first_heading() {
    let merged = markdown_merge("\u{feff}# A\n\ntext\n", "# A\n\nmore\n");
    assert_eq!(merged, "\u{feff}# A\n\ntext\n\nmore\n");
}
