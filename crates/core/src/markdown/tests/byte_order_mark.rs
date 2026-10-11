use super::*;

const BOM: &str = "\u{feff}";

#[test]
fn a_fragment_bom_does_not_reach_the_middle_of_the_file() {
    let merged = markdown_merge("# T\n", "\u{feff}## A\ny\n");
    assert_eq!(merged, "# T\n\n## A\ny\n");
}

#[test]
fn a_fragment_that_is_only_a_bom_adds_nothing() {
    assert_eq!(markdown_merge("# T\n", BOM), "# T\n");
    assert_eq!(markdown_replace("# T\n", BOM), "# T\n");
}

#[test]
fn the_file_bom_stays_first_and_alone() {
    let merged = markdown_merge("\u{feff}# T\n", "\u{feff}## A\ny\n");
    assert_eq!(merged, "\u{feff}# T\n\n## A\ny\n");
}

#[test]
fn a_fragment_bom_is_stripped_before_replacing_a_section() {
    let replaced = markdown_replace("# T\n\n## A\nx\n", "\u{feff}## A\ny\n");
    assert_eq!(replaced, "# T\n\n## A\ny\n");
}

#[test]
fn a_fragment_bom_does_not_reach_an_empty_file() {
    assert_eq!(markdown_merge("", "\u{feff}# A\n"), "# A\n");
}

#[test]
fn the_replace_merge_type_keeps_the_fragment_bom() {
    let fragment = "\u{feff}# A\n".as_bytes();
    let combined = combine_with(Some(MergeType::Replace), b"# T\n", fragment);
    assert_eq!(combined, "\u{feff}# A\n");
}
