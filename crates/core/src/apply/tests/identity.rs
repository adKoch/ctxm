//! The plan has a stable identity: same inputs, same identifier; any other byte, another.

use super::{go_library, plan_go, plan_template, project_with_claude_md, values, GO_TEMPLATE};
use crate::history::tests::memory_files::MemoryProject;
use crate::library::tests::memory_store::MemoryStore;

fn go_id(library: &MemoryStore, project: &MemoryProject) -> String {
    plan_go(library, project).unwrap().id().to_string()
}

#[test]
fn the_same_inputs_give_the_same_identifier() {
    let first = go_id(&go_library(), &project_with_claude_md());
    let second = go_id(&go_library(), &project_with_claude_md());

    assert_eq!(first, second);
    assert_eq!(first.len(), 64);
}

#[test]
fn a_changed_fragment_byte_changes_the_identifier() {
    let changed = go_library().with_fragment_bytes("claude/workflow.md", b"# Workflow\n\nPlan.\n");

    assert_ne!(
        go_id(&changed, &project_with_claude_md()),
        go_id(&go_library(), &project_with_claude_md())
    );
}

#[test]
fn a_changed_project_file_byte_changes_the_identifier() {
    let changed = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy note.\n");

    assert_ne!(
        go_id(&go_library(), &changed),
        go_id(&go_library(), &project_with_claude_md())
    );
}

#[test]
fn a_changed_value_changes_the_identifier() {
    let other = values(&[("lang", "zig")]);
    let project = project_with_claude_md();

    let changed = plan_template(&go_library(), &project, ("go", &other)).unwrap();

    assert_ne!(changed.id(), go_id(&go_library(), &project));
}

#[test]
fn a_changed_merge_type_changes_the_identifier() {
    let template = GO_TEMPLATE.replacen("markdown-merge", "markdown-replace", 1);
    let changed = go_library().with_template("go", &template);
    let project = project_with_claude_md();

    let (old, new) = (go_id(&go_library(), &project), go_id(&changed, &project));

    assert_ne!(old, new);
}
