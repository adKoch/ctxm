use super::outline::Outline;
use super::*;

fn combine_with(merge_type: Option<MergeType>, existing: &[u8], fragment: &[u8]) -> String {
    let combination = Combination {
        target: "CLAUDE.md",
        existing,
        fragment,
        merge_type,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    String::from_utf8(combined.content).expect("text result")
}

fn markdown_merge(existing: &str, fragment: &str) -> String {
    combine_with(
        Some(MergeType::MarkdownMerge),
        existing.as_bytes(),
        fragment.as_bytes(),
    )
}

fn markdown_replace(existing: &str, fragment: &str) -> String {
    combine_with(
        Some(MergeType::MarkdownReplace),
        existing.as_bytes(),
        fragment.as_bytes(),
    )
}

fn titles(text: &str) -> Vec<String> {
    let outline = Outline::parse(text);
    let sections = outline.sections().iter();
    sections.map(|section| section.title.clone()).collect()
}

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
fn a_section_without_a_final_line_break_is_completed() {
    let merged = markdown_merge("## A\ntext", "## A\nmore\n");
    assert_eq!(merged, "## A\ntext\n\nmore\n");
}

#[test]
fn a_new_section_goes_after_a_file_without_a_final_line_break() {
    let merged = markdown_merge("## A\ntext", "## B\nmore\n");
    assert_eq!(merged, "## A\ntext\n\n## B\nmore\n");
}

#[test]
fn a_former_replace_marker_line_is_added_as_text_and_replaces_nothing() {
    let merged = markdown_merge("## A\nold\n", "## A\n<!-- ctxm:replace -->\nnew\n");
    assert_eq!(merged, "## A\nold\n\n<!-- ctxm:replace -->\nnew\n");
}

#[test]
fn replacing_an_empty_section_keeps_its_heading_line() {
    let merged = markdown_replace("## A\n\n## B\n", "## A\nnew\n");
    assert_eq!(merged, "## A\nnew\n\n## B\n");
}

#[test]
fn replacing_a_section_drops_its_subsections_and_adds_unmatched_ones() {
    let existing = "## A\nold\n\n### Sub\nx\n\n## B\nkeep\n";
    let merged = markdown_replace(existing, "## A\nnew\n\n## C\nadded\n");
    assert_eq!(merged, "## A\nnew\n\n## B\nkeep\n\n## C\nadded\n");
}

#[test]
fn replacing_in_a_second_fragment_leaves_the_first_fragments_other_additions() {
    let first = markdown_merge("## A\nold\n\n## B\nb\n", "## A\nmore\n\n## B\nmore b\n");
    let merged = markdown_replace(&first, "## B\nonly\n");
    assert_eq!(merged, "## A\nold\n\nmore\n\n## B\nonly\n");
}

#[test]
fn text_before_the_first_fragment_heading_goes_to_the_end_of_the_file() {
    let merged = markdown_merge("# A\n\ntext\n", "note\n\n## B\nmore\n");
    assert_eq!(merged, "# A\n\ntext\n\nnote\n\n## B\nmore\n");
}

#[test]
fn a_repeated_fragment_section_is_added_not_merged_twice() {
    let merged = markdown_merge("## A\n", "## A\none\n\n## A\ntwo\n");
    assert_eq!(merged, "## A\n\none\n\n## A\ntwo\n");
}

#[test]
fn titles_match_by_level_so_a_deeper_heading_of_the_same_name_is_new() {
    let merged = markdown_merge("## A\n", "### A\ntext\n");
    assert_eq!(merged, "## A\n\n### A\ntext\n");
}

#[test]
fn a_fragment_section_finds_its_title_below_a_title_heading() {
    let merged = markdown_merge("# P\n\n## A\nx\n", "## A\ny\n");
    assert_eq!(merged, "# P\n\n## A\nx\n\ny\n");
}

#[test]
fn replace_acts_on_the_whole_text() {
    let merged = combine_with(Some(MergeType::Replace), b"## A\nold\n", b"## B\n");
    assert_eq!(merged, "## B\n");
}

#[test]
fn a_toml_merge_type_is_refused_and_the_error_names_target_and_type() {
    let given = Combination {
        target: "CLAUDE.md",
        existing: b"## A\n",
        fragment: b"## B\n",
        merge_type: Some(MergeType::TomlMerge),
    };
    let message = MarkdownHandler.combine(&given).unwrap_err().to_string();
    assert!(message.contains("CLAUDE.md") && message.contains("toml-merge"));
}

#[test]
fn text_that_is_not_utf8_is_appended_unread() {
    let combination = Combination {
        target: "CLAUDE.md",
        existing: b"## A\n\xff\n",
        fragment: b"## B\n",
        merge_type: None,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    assert_eq!(combined.content, b"## A\n\xff\n## B\n");
}

#[test]
fn a_marker_line_that_is_not_first_is_text() {
    let fragment = "## Doc\n\n```md\n<!-- ctxm:replace -->\n```\n";
    let merged = markdown_merge("## A\n", fragment);
    assert_eq!(merged, format!("## A\n\n{fragment}"));
}

#[test]
fn a_byte_order_mark_does_not_hide_the_first_heading() {
    let merged = markdown_merge("\u{feff}# A\n\ntext\n", "# A\n\nmore\n");
    assert_eq!(merged, "\u{feff}# A\n\ntext\n\nmore\n");
}

#[test]
fn front_matter_of_a_fragment_is_dropped() {
    let merged = markdown_merge("## A\n", "---\ntitle: x\n---\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn inserted_line_breaks_follow_the_file() {
    let merged = markdown_merge("## A\r\ntext\r\n", "## B\r\nmore\r\n");
    assert_eq!(merged, "## A\r\ntext\r\n\r\n## B\r\nmore\r\n");
}

#[test]
fn an_update_with_the_same_headings_merges_each_section_alone() {
    let outcome = MarkdownHandler.merge(
        "## A\nx\n## B\ny\n",
        "## A\nX\n## B\ny\n",
        "## A\nx\n## B\nY\n",
    );
    assert_eq!(outcome, MergeOutcome::Clean("## A\nX\n## B\nY\n".into()));
}

#[test]
fn an_update_that_adds_a_heading_falls_back_to_lines() {
    let outcome = MarkdownHandler.merge(
        "## A\na\nb\nc\n",
        "## A\nX\nb\nc\n",
        "## A\na\nb\nc\n## B\ny\n",
    );
    let merged = "## A\nX\nb\nc\n## B\ny\n";
    assert_eq!(outcome, MergeOutcome::Clean(merged.into()));
}
