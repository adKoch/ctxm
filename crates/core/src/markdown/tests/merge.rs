use super::*;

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
fn inserted_line_breaks_follow_the_file() {
    let merged = markdown_merge("## A\r\ntext\r\n", "## B\r\nmore\r\n");
    assert_eq!(merged, "## A\r\ntext\r\n\r\n## B\r\nmore\r\n");
}
