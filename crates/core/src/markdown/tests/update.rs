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
