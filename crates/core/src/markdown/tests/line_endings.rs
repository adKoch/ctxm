use super::*;

#[test]
fn inserted_line_breaks_follow_the_file() {
    let merged = markdown_merge("## A\r\ntext\r\n", "## B\r\nmore\r\n");
    assert_eq!(merged, "## A\r\ntext\r\n\r\n## B\r\nmore\r\n");
}

#[test]
fn an_lf_fragment_merged_into_a_crlf_file_is_written_with_crlf() {
    let merged = markdown_merge("## A\r\ntext\r\n", "## A\nmore\n\n## B\nnew\n");
    assert_eq!(merged, "## A\r\ntext\r\n\r\nmore\r\n\r\n## B\r\nnew\r\n");
}

#[test]
fn an_lf_fragment_replacing_a_section_of_a_crlf_file_is_written_with_crlf() {
    let merged = markdown_replace("## A\r\nold\r\n\r\n## B\r\nkeep\r\n", "## A\nnew\nlines\n");
    assert_eq!(merged, "## A\r\nnew\r\nlines\r\n\r\n## B\r\nkeep\r\n");
}

#[test]
fn a_crlf_fragment_merged_into_an_lf_file_is_written_with_lf() {
    let merged = markdown_merge("## A\ntext\n", "## B\r\nmore\r\n");
    assert_eq!(merged, "## A\ntext\n\n## B\nmore\n");
}

#[test]
fn a_file_without_a_line_break_takes_the_style_of_the_fragment() {
    let merged = markdown_merge("# A", "## B\r\nmore\r\n");
    assert_eq!(merged, "# A\r\n\r\n## B\r\nmore\r\n");
}

#[test]
fn a_mixed_file_keeps_the_style_of_its_first_line_break() {
    let merged = markdown_merge("# A\r\ntext\n", "## B\nmore\n");
    assert_eq!(merged, "# A\r\ntext\n\r\n## B\r\nmore\r\n");
}

#[test]
fn a_trailing_lone_cr_is_completed_not_doubled_by_the_crlf_break() {
    let merged = markdown_merge("# A\r\n", "## B\r\nz\r");
    assert_eq!(merged, "# A\r\n\r\n## B\r\nz\r\n");
}

#[test]
fn replace_keeps_the_fragment_bytes() {
    let merged = combine_with(Some(MergeType::Replace), b"# A\r\n", b"# B\ntext\n");
    assert_eq!(merged, "# B\ntext\n");
}
