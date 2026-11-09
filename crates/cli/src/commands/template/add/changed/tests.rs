use super::is_inside;

#[test]
fn a_path_below_a_folder_is_inside_it() {
    assert!(is_inside("notes/skills/x.sh", "notes/skills"));
    assert!(is_inside("notes/skills/deep/x.sh", "notes/skills/"));
}

#[test]
fn the_folder_itself_and_a_sibling_with_the_same_prefix_are_not_inside() {
    assert!(!is_inside("notes/skills", "notes/skills"));
    assert!(!is_inside("notes/skills-more/x.sh", "notes/skills"));
}
