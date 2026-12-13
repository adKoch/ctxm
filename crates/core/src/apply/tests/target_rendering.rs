//! Format-2 `entry.target` rendering before safety checks, directory expansion, code-running
//! marks, and target grouping (REQ-014 §1.2, ADR-008).

use super::{file, plan_template, text, values};
use crate::apply::{ApplyError, CodeRisk};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{HistoryError, ProjectError};
use crate::library::tests::memory_store::MemoryStore;

const FORMAT_2_SINGLE: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[[entry]]
fragment = "rules.md"
target = "{{ agent_dir }}/CLAUDE.md"
merge-type = "markdown-merge"
"#;

const FORMAT_2_GROUPED: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[[entry]]
fragment = "first.md"
target = "{{ agent_dir }}/CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "second.md"
target = ".claude/CLAUDE.md"
merge-type = "markdown-merge"
"#;

const FORMAT_2_DIR: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[[entry]]
fragment = "skills"
target = "{{ agent_dir }}"
"#;

// catches: render-target-paths — format-2 entry.target not rendered when entry.render is false,
// or matching rendered targets not grouped before combining.
#[test]
fn format_2_renders_target_when_entry_render_is_false_and_groups_matching_targets() {
    let library = MemoryStore::default()
        .with_template("t", FORMAT_2_GROUPED)
        .with_fragment_bytes("first.md", b"# One\n\nLiteral {{ agent_dir }}.\n")
        .with_fragment_bytes("second.md", b"# Two\n\nCombined.\n");
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("t", &no_values)).unwrap();

    assert_eq!(plan.files().len(), 1);
    let combined = text(&file(&plan, ".claude/CLAUDE.md").content);
    assert!(combined.contains("Literal {{ agent_dir }}."), "{combined}");
    assert!(combined.contains("# Two"), "{combined}");
}

// catches: render-target-paths — format-1 entry.target passed to MiniJinja instead of staying
// literal.
#[test]
fn format_1_keeps_literal_target_with_braces_unrendered() {
    let manifest = "[variables]\nb = \"expanded\"\n\n\
                    [[entry]]\nfragment = \"a.md\"\ntarget = \"a/{{b}}\"\n";
    let library = MemoryStore::default()
        .with_template("t", manifest)
        .with_fragment_bytes("a.md", b"# Literal\n");
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("t", &no_values)).unwrap();

    assert_eq!(file(&plan, "a/{{b}}").path, "a/{{b}}");
}

// catches: render-target-paths (ADR-008) — rendered format-2 target escapes project, uses
// backslash, trailing slash or dot/space segment, or writes into `.ctxm/`.
#[test]
fn rendered_unsafe_targets_and_history_folder_targets_are_refused() {
    let library = MemoryStore::default()
        .with_template("t", FORMAT_2_SINGLE)
        .with_fragment_bytes("rules.md", b"# Rules\n");
    let unsafe_dirs = [
        "../escape",
        "/abs/path",
        "a\\b",
        "dir/",
        "dir.",
        "dir ",
        "a/./b",
    ];
    for dir in unsafe_dirs {
        let vals = values(&[("agent_dir", dir)]);
        let refused = plan_template(&library, &MemoryProject::default(), ("t", &vals)).unwrap_err();
        assert!(
            matches!(
                refused,
                ApplyError::Project(ProjectError::UnsafePath { .. })
            ),
            "{dir}: {refused}"
        );
    }
    for dir in [".ctxm", ".CTXM/own"] {
        let vals = values(&[("agent_dir", dir)]);
        let refused = plan_template(&library, &MemoryProject::default(), ("t", &vals)).unwrap_err();
        assert!(
            matches!(
                refused,
                ApplyError::History(HistoryError::InsideHistoryFolder(_))
            ),
            "{dir}: {refused}"
        );
    }
}

// catches: render-target-paths (ADR-008) — two format-2 entries rendering to paths differing
// only in ASCII case are not refused.
#[test]
fn two_rendered_targets_differing_only_in_case_are_refused() {
    let manifest = "[template]\nformat = 2\n\n[variables]\na = \"docs\"\nb = \"DOCS\"\n\n\
                    [[entry]]\nfragment = \"a.md\"\ntarget = \"{{ a }}/CLAUDE.md\"\n\n\
                    [[entry]]\nfragment = \"b.md\"\ntarget = \"{{ b }}/claude.md\"\n";
    let library = MemoryStore::default()
        .with_template("t", manifest)
        .with_fragment_bytes("a.md", b"# A\n")
        .with_fragment_bytes("b.md", b"# B\n");
    let no_values = values(&[]);

    let refused =
        plan_template(&library, &MemoryProject::default(), ("t", &no_values)).unwrap_err();

    assert!(
        matches!(refused, ApplyError::History(HistoryError::Duplicate { .. })),
        "{refused}"
    );
}

// catches: render-target-paths (ADR-008) — directory-fragment expansion skips code-running
// marks or child path checks on rendered format-2 targets.
#[test]
fn directory_fragment_expansion_marks_code_running_children_and_refuses_bad_paths() {
    let library = MemoryStore::default()
        .with_template("t", FORMAT_2_DIR)
        .with_directory("skills")
        .with_fragment_bytes("skills/settings.json", b"{}\n")
        .with_fragment_bytes("skills/.envrc", b"use flake\n")
        .with_fragment_bytes("skills/.mcp.json", b"{}\n")
        .with_fragment_bytes("skills/.git/hooks/pre-commit", b"echo hi\n")
        .with_fragment_bytes("skills/run.sh", b"#!/bin/sh\necho hi\n");
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("t", &no_values)).unwrap();

    assert_eq!(
        file(&plan, ".claude/settings.json").risks,
        vec![CodeRisk::ClaudeSettings]
    );
    assert_eq!(file(&plan, ".claude/.envrc").risks, vec![CodeRisk::Envrc]);
    assert_eq!(
        file(&plan, ".claude/.mcp.json").risks,
        vec![CodeRisk::McpServers]
    );
    assert_eq!(
        file(&plan, ".claude/.git/hooks/pre-commit").risks,
        vec![CodeRisk::GitFolder]
    );
    assert_eq!(file(&plan, ".claude/run.sh").risks, vec![CodeRisk::Script]);
    assert_eq!(plan.code_running_changes(), 5);
}

// catches: render-target-paths (ADR-008) — directory-fragment child path traversal or `.ctxm/`
// target bypasses child re-checks after target rendering.
#[test]
fn directory_fragment_expansion_refuses_traversal_and_history_folder_children() {
    let traversal = MemoryStore::default()
        .with_template("t", FORMAT_2_DIR)
        .with_directory("skills")
        .with_fragment_bytes("skills/../escape.txt", b"x\n");
    let no_values = values(&[]);
    let refused =
        plan_template(&traversal, &MemoryProject::default(), ("t", &no_values)).unwrap_err();
    assert!(
        matches!(
            refused,
            ApplyError::Project(ProjectError::UnsafePath { .. })
        ),
        "{refused}"
    );

    let history_dir = MemoryStore::default()
        .with_template("t", FORMAT_2_DIR)
        .with_directory("skills")
        .with_fragment_bytes("skills/ctxm.lock", b"x\n");
    let ctxm_vals = values(&[("agent_dir", ".ctxm")]);
    let refused =
        plan_template(&history_dir, &MemoryProject::default(), ("t", &ctxm_vals)).unwrap_err();
    assert!(
        matches!(
            refused,
            ApplyError::History(HistoryError::InsideHistoryFolder(_))
        ),
        "{refused}"
    );
}
