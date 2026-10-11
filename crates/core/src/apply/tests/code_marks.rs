//! The plan says which changes can run code (ADR-008).

use super::{file, plan_template, values};
use crate::apply::CodeRisk;
use crate::history::tests::memory_files::MemoryProject;
use crate::library::tests::memory_store::MemoryStore;

const RISKY_TEMPLATE: &str = r#"
[[entry]]
fragment = "hook.sh"
target = ".claude/hooks/format.sh"

[[entry]]
fragment = "envrc"
target = ".envrc"

[[entry]]
fragment = "mcp.json"
target = ".mcp.json"

[[entry]]
fragment = "settings.json"
target = ".claude/settings.local.json"

[[entry]]
fragment = "script"
target = "tools/release"

[[entry]]
fragment = "notes.md"
target = "docs/notes.md"
"#;

fn risky_library() -> MemoryStore {
    MemoryStore::default()
        .with_template("risky", RISKY_TEMPLATE)
        .with_fragment_bytes("hook.sh", b"cargo fmt\n")
        .with_executable("hook.sh")
        .with_fragment_bytes("envrc", b"use flake\n")
        .with_fragment_bytes("mcp.json", b"{}\n")
        .with_fragment_bytes("settings.json", b"{}\n")
        .with_fragment_bytes("script", b"#!/bin/sh\necho release\n")
        .with_fragment_bytes("notes.md", b"# Notes\n")
}

#[test]
fn each_change_that_can_run_code_is_marked_with_why() {
    let library = risky_library();
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("risky", &no_values)).unwrap();

    let risks = |path| file(&plan, path).risks.clone();
    assert_eq!(risks(".claude/hooks/format.sh"), vec![CodeRisk::Executable]);
    assert_eq!(risks(".envrc"), vec![CodeRisk::Envrc]);
    assert_eq!(risks(".mcp.json"), vec![CodeRisk::McpServers]);
    assert_eq!(
        risks(".claude/settings.local.json"),
        vec![CodeRisk::ClaudeSettings]
    );
    assert_eq!(risks("tools/release"), vec![CodeRisk::Script]);
    assert_eq!(risks("docs/notes.md"), vec![]);
}

#[test]
fn the_plan_counts_the_marked_changes() {
    let library = risky_library();
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("risky", &no_values)).unwrap();

    assert_eq!(plan.code_running_changes(), 5);
}

#[test]
fn the_executable_flag_of_the_library_reaches_the_history() {
    let library = risky_library();
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("risky", &no_values)).unwrap();

    let hook = plan.history().file(".claude/hooks/format.sh").unwrap();
    assert!(hook.executable);
    assert!(!plan.history().file("tools/release").unwrap().executable);
}

#[test]
fn names_are_matched_ignoring_letter_case_and_git_folders_are_marked() {
    let template = "[[entry]]\nfragment = \"a\"\ntarget = \".ENVRC\"\n\n\
                    [[entry]]\nfragment = \"a\"\ntarget = \".git/hooks/pre-commit\"\n";
    let library = MemoryStore::default()
        .with_template("odd", template)
        .with_fragment_bytes("a", b"x\n");
    let no_values = values(&[]);

    let plan = plan_template(&library, &MemoryProject::default(), ("odd", &no_values)).unwrap();

    assert_eq!(file(&plan, ".ENVRC").risks, vec![CodeRisk::Envrc]);
    let hook = &file(&plan, ".git/hooks/pre-commit").risks;
    assert_eq!(hook, &vec![CodeRisk::GitFolder]);
}
