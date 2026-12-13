//! Format-2 `entry.target` rendering during update: moving files when a variable changes
//! follows `released::release` rules, `Writers::read` matches rendered targets, and unsafe
//! rendered targets are refused before planning (REQ-014 §1.2, ADR-008).

use super::{builtins, edit, file, plan_with, text, values};
use crate::apply::{ApplyError, ApplyRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, HistoryError, ProjectError, ProjectFiles};
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::update::{UpdateChange, UpdateError};

const FORMAT_2_TEMPLATE: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"

[[entry]]
fragment = "created.md"
target = "{{ agent_dir }}/created.md"

[[entry]]
fragment = "existing.md"
target = "{{ agent_dir }}/existing.md"
merge-type = "markdown-merge"
"#;

const EXISTING_BEFORE: &str = "# Mine\n\nOriginal.\n";

fn format_2_library() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", FORMAT_2_TEMPLATE)
        .with_fragment_bytes("created.md", b"# Created\n")
        .with_fragment_bytes("existing.md", b"# Added\n\nFrom template.\n")
}

fn applied_format_2(before: MemoryProject) -> MemoryProject {
    let (project_builtins, vals) = (builtins(), values(&[("agent_dir", ".claude")]));
    let request = ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values: &vals,
        project: &project_builtins,
    };
    let mut project = before;
    let plan = plan_first_in_any_commit(&format_2_library(), &project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    project
}

// catches: render-target-paths — variable change on update leaves unedited old path behind,
// fails to restore pre-existing base, or fails to record template ownership on new rendered path.
#[test]
fn changing_a_variable_moves_unedited_files_and_records_new_rendered_writers() {
    let before = MemoryProject::default().with_file(".claude/existing.md", EXISTING_BEFORE);
    let mut project = applied_format_2(before);
    let moved = values(&[("agent_dir", ".codex")]);

    let plan = plan_with(&format_2_library(), &project, &moved).unwrap();

    assert_eq!(file(&plan, ".claude/created.md").change, UpdateChange::Drop);
    assert_eq!(
        file(&plan, ".claude/existing.md").change,
        UpdateChange::Drop
    );
    assert_eq!(
        text(file(&plan, ".claude/existing.md").content.as_ref()),
        EXISTING_BEFORE
    );
    assert_eq!(
        file(&plan, ".codex/created.md").change,
        UpdateChange::Create
    );
    assert_eq!(
        file(&plan, ".codex/existing.md").change,
        UpdateChange::Create
    );

    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(project.text(".claude/created.md"), None);
    assert_eq!(
        project.text(".claude/existing.md").as_deref(),
        Some(EXISTING_BEFORE)
    );
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(
        history.file(".codex/created.md").unwrap().templates,
        vec!["go"]
    );
    assert_eq!(
        history.file(".codex/existing.md").unwrap().templates,
        vec!["go"]
    );
}

// catches: render-target-paths — variable change on update deletes or overwrites locally edited
// files at the old rendered path instead of keeping/holding them via released::release.
#[test]
fn changing_a_variable_keeps_and_holds_locally_edited_files_at_the_old_path() {
    let before = MemoryProject::default().with_file(".claude/existing.md", EXISTING_BEFORE);
    let mut project = applied_format_2(before);
    edit(&mut project, ".claude/created.md", "# Edited created\n");
    edit(&mut project, ".claude/existing.md", "# Edited existing\n");
    let moved = values(&[("agent_dir", ".codex")]);

    let plan = plan_with(&format_2_library(), &project, &moved).unwrap();

    assert_eq!(file(&plan, ".claude/created.md").change, UpdateChange::Keep);
    assert_eq!(
        file(&plan, ".claude/existing.md").change,
        UpdateChange::Keep
    );
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(
        project.text(".claude/created.md").as_deref(),
        Some("# Edited created\n")
    );
    assert_eq!(
        project.text(".claude/existing.md").as_deref(),
        Some("# Edited existing\n")
    );
    let history = load_history(&project).unwrap().unwrap();
    assert!(history.file(".claude/created.md").is_none());
    assert!(history.file(".claude/existing.md").unwrap().has_base);
    assert_eq!(
        project.text(".ctxm/base/.claude/existing.md").as_deref(),
        Some(EXISTING_BEFORE)
    );
}

// catches: render-target-paths (ADR-008) — update accepts a variable value that renders a
// format-2 target outside the project or into `.ctxm/`.
#[test]
fn update_refuses_unsafe_and_history_folder_rendered_targets() {
    let project = applied_format_2(MemoryProject::default());

    let traversal = plan_with(
        &format_2_library(),
        &project,
        &values(&[("agent_dir", "../escape")]),
    )
    .unwrap_err();
    assert!(
        matches!(
            traversal,
            UpdateError::Plan(ApplyError::Project(ProjectError::UnsafePath { .. }))
        ),
        "{traversal}"
    );

    let history_dir = plan_with(
        &format_2_library(),
        &project,
        &values(&[("agent_dir", ".ctxm")]),
    )
    .unwrap_err();
    assert!(
        matches!(
            history_dir,
            UpdateError::Plan(ApplyError::History(HistoryError::InsideHistoryFolder(_)))
        ),
        "{history_dir}"
    );
}
