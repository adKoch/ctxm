use super::*;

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

/// A last section that is only its heading holds no line break: its markers still take the file's.
#[test]
fn a_section_without_a_line_break_is_marked_in_the_files_line_ending() {
    let outcome = MarkdownHandler.merge(
        "## A\r\nx\r\n## B\r\nold",
        "## A\r\nx\r\n## B",
        "## A\r\nx\r\n## B\r\nnew",
    );
    let marked = "## A\r\nx\r\n<<<<<<< ours\r\n## B\r\n||||||| original\r\n## B\r\nold\r\n\
                  =======\r\n## B\r\nnew\r\n>>>>>>> theirs\r\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.into()));
}

#[test]
fn a_section_in_another_style_is_marked_in_the_files_first_break_style() {
    let outcome = MarkdownHandler.merge("# T\r\n## A\nc\n", "# T\r\n## A\nb\n", "# T\r\n## A\nd\n");
    let marked =
        "# T\r\n## A\n<<<<<<< ours\r\nb\n||||||| original\r\nc\n=======\r\nd\n>>>>>>> theirs\r\n";
    assert_eq!(outcome, MergeOutcome::Conflicted(marked.into()));
}
