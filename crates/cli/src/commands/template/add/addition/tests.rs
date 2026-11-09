use super::merge_type_of;

#[test]
fn a_file_with_a_format_default_keeps_it_whatever_the_other_merge_type() {
    assert_eq!(
        merge_type_of("CLAUDE.md", "skip-if-exists"),
        "markdown-merge"
    );
    assert_eq!(
        merge_type_of(".claude/settings.json", "replace"),
        "json-merge"
    );
    assert_eq!(merge_type_of("ctxm.toml", "replace"), "toml-merge");
}

#[test]
fn a_file_without_a_format_default_gets_the_other_merge_type() {
    assert_eq!(
        merge_type_of("scripts/check.sh", "skip-if-exists"),
        "skip-if-exists"
    );
    assert_eq!(merge_type_of(".envrc", "replace"), "replace");
}
