//! TOML handler: toml-merge with comments kept and the per-key 3-way update (TSK-004).

use ctxm_core::{
    ContentProblem, ContentSource, FormatHandler, MergeType, TomlHandler, WarningKind,
};
use ctxm_e2e::{clean, combine_bytes, combine_text, conflicted, content_of};

const CARGO_TOML: &str = "# Workspace manifest\n[package]\nname = \"acme\" # the crate\nversion = \"0.1.0\"\n\n# Dependencies, keep sorted\n[dependencies]\nserde = { version = \"1\", features = [\"derive\"] }\nclap.workspace = true\n\n[[bin]]\nname = \"acme\"\npath = \"src/main.rs\"\n\n[[bin]]\nname = \"acme-admin\"\npath = \"src/admin.rs\"\n";

fn toml_merge(existing: &str, fragment: &str) -> String {
    combine_text(
        &TomlHandler::new(),
        existing,
        fragment,
        Some(MergeType::TomlMerge),
    )
}

fn toml_override(existing: &str, fragment: &str) -> String {
    let handler = TomlHandler::new();
    combine_text(&handler, existing, fragment, Some(MergeType::TomlOverride))
}

#[test]
fn missing_keys_are_added_and_existing_values_kept() {
    let result = toml_merge("[a]\nx = 1\n", "[a]\nx = 2\ny = 3\n");
    assert_eq!(result, "[a]\nx = 1\ny = 3\n");
}

#[test]
fn override_changes_only_the_marked_key() {
    let result = toml_override("[a]\nx = 1\nz = 9\n", "[a]\nx = 2\ny = 3\n");
    assert!(result.contains("x = 2") && result.contains("z = 9") && result.contains("y = 3"));
    assert!(!result.contains("x = 1"));
}

#[test]
fn a_real_cargo_toml_keeps_every_comment_and_blank_line() {
    let fragment = "[dependencies]\nanyhow = \"1\"\n\n[lints.clippy]\nunwrap_used = \"deny\"\n";
    let result = toml_merge(CARGO_TOML, fragment);
    for kept in [
        "# Workspace manifest",
        "# the crate",
        "# Dependencies, keep sorted",
    ] {
        assert!(result.contains(kept), "lost `{kept}`:\n{result}");
    }
    assert!(result.contains("anyhow = \"1\"") && result.contains("unwrap_used"));
    assert_eq!(result.matches("[[bin]]").count(), 2);
    assert!(
        result.contains("\n\n# Dependencies"),
        "blank line before comment lost"
    );
}

#[test]
fn dotted_keys_and_inline_tables_survive_untouched() {
    let result = toml_merge(CARGO_TOML, "[dependencies]\nanyhow = \"1\"\n");
    assert!(result.contains("clap.workspace = true"));
    assert!(result.contains("serde = { version = \"1\", features = [\"derive\"] }"));
}

#[test]
fn a_fragment_array_of_tables_never_deletes_the_files_entries() {
    let fragment = "[[bin]]\nname = \"other\"\npath = \"src/other.rs\"\n";
    let result = toml_merge(CARGO_TOML, fragment);
    assert!(result.contains("acme-admin") && result.contains("src/main.rs"));
}

#[test]
fn a_pyproject_gains_tool_settings_without_touching_its_comments() {
    let existing = "[project]\nname = \"acme\" # distribution name\ndependencies = [\n  \"requests\", # http\n  \"rich\",\n]\n\n[tool.ruff]\nline-length = 100\n";
    let fragment = "[tool.ruff]\nline-length = 88\ntarget-version = \"py312\"\n\n[tool.pytest.ini_options]\naddopts = \"-q\"\n";
    let result = toml_merge(existing, fragment);
    assert!(result.contains("# distribution name") && result.contains("\"requests\", # http"));
    assert!(result.contains("line-length = 100") && !result.contains("line-length = 88"));
    assert!(result.contains("target-version = \"py312\"") && result.contains("addopts"));
}

#[test]
fn crlf_toml_keeps_crlf_after_a_merge() {
    let existing = "# c\r\n[a]\r\nx = 1\r\n";
    let result = toml_merge(existing, "[a]\ny = 2\n");
    assert!(
        !result.replace("\r\n", "").contains('\n'),
        "bare LF:\n{result:?}"
    );
    assert!(result.contains("# c") && result.contains("y = 2"));
}

#[test]
fn invalid_existing_toml_is_left_unchanged_with_a_warning() {
    let broken = "[a\nx = = 1\n";
    let combined = combine_bytes(
        &TomlHandler::new(),
        broken.as_bytes(),
        b"[a]\ny = 1\n",
        Some(MergeType::TomlMerge),
    );
    assert_eq!(content_of(&combined), broken);
    let invalid_toml = WarningKind::Unreadable {
        source: ContentSource::Existing,
        problem: ContentProblem::InvalidToml,
    };
    assert_eq!(combined.warnings[0].kind, invalid_toml);
}

#[test]
fn update_keeps_a_local_change_and_the_new_render_key_in_one_table() {
    let base = "[tool]\n# note\nx = 1\ny = 1\n";
    let ours = "[tool]\n# note\nx = 5\ny = 1\n";
    let theirs = "[tool]\n# note\nx = 1\ny = 2\n";
    let merged = clean(TomlHandler::new().merge(base, ours, theirs));
    assert!(merged.contains("x = 5") && merged.contains("y = 2") && merged.contains("# note"));
}

#[test]
fn update_keeps_a_local_key_the_render_never_had_and_adds_new_ones() {
    let base = "[a]\nx = 1\n";
    let ours = "[a]\nx = 1\nmine = true # local\n";
    let theirs = "[a]\nx = 1\nnew = 2\n";
    let merged = clean(TomlHandler::new().merge(base, ours, theirs));
    assert!(merged.contains("mine = true # local") && merged.contains("new = 2"));
}

#[test]
fn update_the_same_key_set_differently_conflicts_and_names_key_and_values() {
    let base = "[a]\nx = 1\ny = 1\n";
    let marked =
        conflicted(TomlHandler::new().merge(base, "[a]\nx = 2\ny = 1\n", "[a]\nx = 3\ny = 1\n"));
    assert!(marked.contains('x') && marked.contains("= 2") && marked.contains("= 3"));
}

#[test]
fn update_a_locally_changed_key_removed_by_the_render_is_not_dropped_silently() {
    let base = "[a]\nx = 1\ny = 1\n";
    let ours = "[a]\nx = 42\ny = 1\n";
    let theirs = "[a]\ny = 1\n";
    let outcome = TomlHandler::new().merge(base, ours, theirs);
    let text = match outcome {
        ctxm_core::MergeOutcome::Clean(text) | ctxm_core::MergeOutcome::Conflicted(text) => text,
    };
    assert!(text.contains("42"), "local value lost:\n{text}");
}

#[test]
fn update_of_a_cargo_toml_with_a_local_comment_and_an_array_of_tables() {
    let ours = CARGO_TOML.replace("version = \"0.1.0\"", "version = \"0.1.0\" # bumped by me");
    let theirs = CARGO_TOML.replace("name = \"acme-admin\"", "name = \"acme-ctl\"");
    let merged = clean(TomlHandler::new().merge(CARGO_TOML, &ours, &theirs));
    assert!(merged.contains("# bumped by me") && merged.contains("acme-ctl"));
}
