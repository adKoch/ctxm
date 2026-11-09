use crate::library::AuthoredFile;

#[test]
fn markdown_toml_and_json_files_get_their_format_merge_type() {
    let merge_type = AuthoredFile::format_merge_type;
    assert_eq!(merge_type("CLAUDE.md"), Some("markdown-merge"));
    assert_eq!(
        merge_type(".claude/agents/Worker.MD"),
        Some("markdown-merge")
    );
    assert_eq!(merge_type("config/ctxm.toml"), Some("toml-merge"));
    assert_eq!(merge_type(".claude/settings.json"), Some("json-merge"));
}

#[test]
fn any_other_file_has_no_format_merge_type() {
    let merge_type = AuthoredFile::format_merge_type;
    assert_eq!(merge_type("scripts/check.sh"), None);
    assert_eq!(merge_type("notes.md/README"), None);
    assert_eq!(merge_type(".envrc"), None);
}
