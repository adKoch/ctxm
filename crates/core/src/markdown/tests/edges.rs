use super::*;

const FRAGMENT: &str = "## A\ny\n\n## B\nz\n";

#[test]
fn edits_at_one_offset_leave_one_blank_line_after_a_file_without_a_final_break() {
    assert_eq!(
        markdown_merge("## A\nx", FRAGMENT),
        "## A\nx\n\ny\n\n## B\nz\n"
    );
}

#[test]
fn a_one_line_file_without_a_break_gets_one_blank_line_before_the_sections() {
    assert_eq!(
        markdown_merge("# T", FRAGMENT),
        "# T\n\n## A\ny\n\n## B\nz\n"
    );
}

#[test]
fn an_empty_file_becomes_the_fragment() {
    assert_eq!(markdown_merge("", FRAGMENT), FRAGMENT);
}

#[test]
fn a_preamble_keeps_its_blank_line_in_an_empty_file() {
    let fragment = "intro\n\n## A\ny\n";
    assert_eq!(markdown_merge("", fragment), fragment);
}

#[test]
fn a_lone_carriage_return_is_completed_once_for_several_edits() {
    let merged = markdown_merge("## A\r\nx\r", FRAGMENT);
    assert_eq!(merged, "## A\r\nx\r\n\r\ny\r\n\r\n## B\r\nz\r\n");
}

#[test]
fn replace_and_an_added_section_are_one_blank_line_apart() {
    let replaced = markdown_replace("## A\nx", FRAGMENT);
    assert_eq!(replaced, "## A\ny\n\n## B\nz\n");
}

#[test]
fn replace_in_a_crlf_file_ending_in_a_lone_carriage_return() {
    let replaced = markdown_replace("## A\r\nx\r", FRAGMENT);
    assert_eq!(replaced, "## A\r\ny\r\n\r\n## B\r\nz\r\n");
}
