use super::*;

#[test]
fn a_former_replace_marker_line_is_added_as_text_and_replaces_nothing() {
    let merged = markdown_merge("## A\nold\n", "## A\n<!-- ctxm:replace -->\nnew\n");
    assert_eq!(merged, "## A\nold\n\n<!-- ctxm:replace -->\nnew\n");
}

#[test]
fn a_marker_line_that_is_not_first_is_text() {
    let fragment = "## Doc\n\n```md\n<!-- ctxm:replace -->\n```\n";
    let merged = markdown_merge("## A\n", fragment);
    assert_eq!(merged, format!("## A\n\n{fragment}"));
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
