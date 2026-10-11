use super::*;

#[test]
fn front_matter_of_a_fragment_is_dropped() {
    let merged = markdown_merge("## A\n", "---\ntitle: x\n---\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn a_leading_horizontal_rule_is_text_not_front_matter() {
    let fragment = "---\n\npreamble text\n\n---\n\n## B\ntext\n";
    let merged = markdown_merge("## A\n", fragment);
    assert_eq!(
        merged,
        "## A\n\n---\n\npreamble text\n\n---\n\n## B\ntext\n"
    );
}

#[test]
fn front_matter_closed_by_three_dots_is_dropped() {
    let merged = markdown_merge("## A\n", "---\ntitle: x\n...\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn front_matter_behind_a_byte_order_mark_is_dropped() {
    let merged = markdown_merge("## A\n", "\u{feff}---\ntitle: x\n---\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n## B\ntext\n");
}

#[test]
fn an_unclosed_opening_rule_is_text() {
    let merged = markdown_merge("## A\n", "---\nnote\n\n## B\ntext\n");
    assert_eq!(merged, "## A\n\n---\nnote\n\n## B\ntext\n");
}

#[test]
fn front_matter_ends_where_the_outline_sees_the_first_heading() {
    let fragment = "---\ntitle: x\n---\n## B\ntext\n";
    assert_eq!(titles(fragment), ["B"]);
    assert_eq!(lines::strip_front_matter(fragment), "## B\ntext\n");
}
