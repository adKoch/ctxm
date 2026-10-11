use super::outline::Outline;
use super::*;

fn combine_with(strategy: Option<Strategy>, existing: &[u8], fragment: &[u8]) -> String {
    let combination = Combination {
        target: "CLAUDE.md",
        existing,
        fragment,
        strategy,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    String::from_utf8(combined.content).expect("text result")
}

fn section_merge(existing: &str, fragment: &str) -> String {
    combine_with(
        Some(Strategy::SectionMerge),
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
    let merged = section_merge("## A\ntext", "## A\nmore\n");
    assert_eq!(merged, "## A\ntext\n\nmore\n");
}

#[test]
fn a_new_section_goes_after_a_file_without_a_final_line_break() {
    let merged = section_merge("## A\ntext", "## B\nmore\n");
    assert_eq!(merged, "## A\ntext\n\n## B\nmore\n");
}

#[test]
fn the_replace_marker_is_never_written() {
    let merged = section_merge("## A\n", "## B\n<!-- ctxm:replace -->\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn replacing_an_empty_section_keeps_its_heading_line() {
    let merged = section_merge("## A\n\n## B\n", "## A\n<!-- ctxm:replace -->\nnew\n");
    assert_eq!(merged, "## A\nnew\n\n## B\n");
}

#[test]
fn text_before_the_first_fragment_heading_goes_to_the_end_of_the_file() {
    let merged = section_merge("# A\n\ntext\n", "note\n\n## B\nmore\n");
    assert_eq!(merged, "# A\n\ntext\n\nnote\n\n## B\nmore\n");
}

#[test]
fn a_repeated_fragment_section_is_added_not_merged_twice() {
    let merged = section_merge("## A\n", "## A\none\n\n## A\ntwo\n");
    assert_eq!(merged, "## A\n\none\n\n## A\ntwo\n");
}

#[test]
fn titles_match_by_level_so_a_deeper_heading_of_the_same_name_is_new() {
    let merged = section_merge("## A\n", "### A\ntext\n");
    assert_eq!(merged, "## A\n\n### A\ntext\n");
}

#[test]
fn a_fragment_section_finds_its_title_below_a_title_heading() {
    let merged = section_merge("# P\n\n## A\nx\n", "## A\ny\n");
    assert_eq!(merged, "# P\n\n## A\nx\n\ny\n");
}

#[test]
fn the_other_strategies_act_on_the_whole_text() {
    let merged = combine_with(Some(Strategy::Append), b"## A\n", b"## A\n");
    assert_eq!(merged, "## A\n## A\n");
}

#[test]
fn text_that_is_not_utf8_is_appended_unread() {
    let combination = Combination {
        target: "CLAUDE.md",
        existing: b"## A\n\xff\n",
        fragment: b"## B\n",
        strategy: None,
    };
    let combined = MarkdownHandler.combine(&combination).expect("combines");
    assert_eq!(combined.content, b"## A\n\xff\n## B\n");
}

#[test]
fn a_marker_line_that_is_not_first_is_text() {
    let fragment = "## Doc\n\n```md\n<!-- ctxm:replace -->\n```\n";
    let merged = section_merge("## A\n", fragment);
    assert_eq!(merged, format!("## A\n\n{fragment}"));
}

#[test]
fn a_byte_order_mark_does_not_hide_the_first_heading() {
    let merged = section_merge("\u{feff}# A\n\ntext\n", "# A\n\nmore\n");
    assert_eq!(merged, "\u{feff}# A\n\ntext\n\nmore\n");
}

#[test]
fn front_matter_of_a_fragment_is_dropped() {
    let merged = section_merge("## A\n", "---\ntitle: x\n---\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn inserted_line_breaks_follow_the_file() {
    let merged = section_merge("## A\r\ntext\r\n", "## B\r\nmore\r\n");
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
