//! Format-2 manifest parsing, deferred `entry.target`, `[presets.<name>]` gating, and
//! `check_storable` refusal of `(`, `)`, `,` (REQ-014).

use std::collections::BTreeMap;

use super::memory_store::MemoryStore;
use crate::library::{
    check_relative, check_storable, flatten, library_warnings, Library, LibraryError,
    LibraryWarning, Manifest, PathProblem, PresetNameProblem, TemplateFormat, VariableProblem,
};

// catches: format-1 manifest losing literal semantics when `[template] format` is omitted or 1.
#[test]
fn omitted_or_format_one_keeps_literal_target_semantics() {
    let text = r#"
[[entry]]
fragment = "a.md"
target = "a/{{b}}"
"#;
    let store = MemoryStore::default()
        .with_template("legacy", text)
        .with_fragment("a.md");

    let flattened = flatten(Library::of(&store), "legacy").unwrap();

    assert_eq!(flattened.entries[0].target, "a/{{b}}");
    assert_eq!(flattened.entries[0].target_format, TemplateFormat::V1);
    assert!(!flattened.entries[0].renders_target());
}

// catches: unknown `[template] format` integers (0, -1, 99) silently falling back to format 1.
#[test]
fn unknown_format_integers_are_refused() {
    for bad in [0, -1, 3, 99] {
        let text = format!("[template]\nformat = {bad}\n");
        let error = Manifest::parse("future", &text).unwrap_err();
        assert_eq!(
            error,
            LibraryError::UnsupportedFormat {
                template: "future".to_string(),
                format: bad,
            }
        );
    }
}

// catches: `[presets.*]` accepted in format-1 manifests instead of requiring format = 2.
#[test]
fn presets_in_format_one_are_refused() {
    let text = r#"
[presets.claude]
agent_dir = ".claude"
"#;
    let error = Manifest::parse("legacy", text).unwrap_err();
    assert!(matches!(error, LibraryError::Unreadable { ref template, .. } if template == "legacy"));
}

// catches: format-2 failing to parse `[presets.<name>]` or rejecting deferred target expressions.
#[test]
fn format_two_parses_presets_and_defers_target_path_check() {
    let text = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[presets.antigravity]
agent_dir = ".agent"

[[entry]]
fragment = "planner.md"
target = "{{ agent_dir }}/agents/planner.md"
"#;
    let manifest = Manifest::parse("agent", text).unwrap();
    assert_eq!(manifest.format, TemplateFormat::V2);
    assert_eq!(
        manifest.presets.get("antigravity"),
        Some(&BTreeMap::from([(
            "agent_dir".to_string(),
            ".agent".to_string()
        )]))
    );

    let store = MemoryStore::default()
        .with_template("agent", text)
        .with_fragment("planner.md");
    let flattened = flatten(Library::of(&store), "agent").unwrap();
    assert_eq!(flattened.entries[0].target_format, TemplateFormat::V2);
    assert!(flattened.entries[0].renders_target());
}

// catches: format-2 skipping `check_relative` on `entry.fragment` when deferring `entry.target`.
#[test]
fn format_two_still_checks_fragment_paths_immediately() {
    let text = r#"
[template]
format = 2

[[entry]]
fragment = "../escape.md"
target = "{{ agent_dir }}/out.md"
"#;
    let store = MemoryStore::default().with_template("agent", text);
    let error = flatten(Library::of(&store), "agent").unwrap_err();
    assert!(matches!(error, LibraryError::InvalidEntry { .. }));
}

// catches: malformed preset names or reserved variable names inside `[presets.<name>]`.
#[test]
fn format_two_refuses_bad_preset_names_and_reserved_variables() {
    let bad_name = "[template]\nformat = 2\n[presets.\"../bad\"]\nx = \"1\"\n";
    let error = Manifest::parse("agent", bad_name).unwrap_err();
    assert_eq!(
        error,
        LibraryError::InvalidPresetName {
            template: "agent".to_string(),
            name: "../bad".to_string(),
            problem: PresetNameProblem::InvalidCharacter,
        }
    );

    let reserved = "[template]\nformat = 2\n[presets.claude]\nproject = \"x\"\n";
    let error = Manifest::parse("agent", reserved).unwrap_err();
    assert_eq!(
        error,
        LibraryError::InvalidVariable {
            template: "agent".to_string(),
            name: "project".to_string(),
            problem: VariableProblem::Reserved,
        }
    );
}

// catches: `[[entry]] link` accepting preset or other settings in format 2.
#[test]
fn links_remain_preset_free_in_format_two() {
    let text = r#"
[template]
format = 2

[[entry]]
link = "base"
presets = ["claude"]
"#;
    let error = Manifest::parse("agent", text).unwrap_err();
    assert!(matches!(error, LibraryError::Unreadable { .. }));
}

// catches: newly authored template names containing `(`, `)`, or `,` colliding with preset syntax,
// while existing templates with those characters must stay readable via `check_relative`.
#[test]
fn check_storable_forbids_preset_delimiters_while_check_relative_keeps_them_readable() {
    for name in ["a(b)", "a)b", "a,b", "group/a(p1,p2)"] {
        assert_eq!(
            check_storable(name),
            Err(PathProblem::ReservedCharacter),
            "{name}"
        );
        assert_eq!(check_relative(name), Ok(()), "{name}");
    }
}

// catches: `library_warnings` crashing instead of listing format-2 manifest errors as unreadable.
#[test]
fn unsupported_format_is_reported_as_unreadable_in_library_status() {
    let store = MemoryStore::default().with_template("future", "[template]\nformat = 99\n");

    let warnings = library_warnings(Library::of(&store)).unwrap();

    assert!(matches!(
        warnings.as_slice(),
        [LibraryWarning::Unreadable { template, error: LibraryError::UnsupportedFormat { format: 99, .. } }]
        if template == "future"
    ));
}
