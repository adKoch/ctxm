//! Scoped multi-instance update, scoped unapply, and bare-name ambiguity refusals (REQ-014 §3).

use std::collections::BTreeMap;

use super::instances::{agent_store, apply_instance, builtins};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::Library;
use crate::unapply::{plan_unapplying, TakeOut, UnapplyError, Unapplying};
use crate::update::{
    plan_scoped_update, ScopedUpdate, UpdateError, UpdateRequest, UpdateScope, UpdateTo,
};

// catches: scoped update affecting sibling instances, unapplying one instance removing a shared
// file still owned by another instance, or bare-name update/unapply failing to report ambiguity.
#[test]
fn scoped_update_and_unapply_isolate_instances_and_refuse_ambiguous_bare_names() {
    let store = agent_store();
    let releases = MemoryLibrary::new(store.clone());
    let mut project = MemoryProject::default();
    apply_instance(
        &store,
        &releases,
        (&mut project, &["claude"], &[("role", "v1")]),
    )
    .unwrap();
    apply_instance(
        &store,
        &releases,
        (&mut project, &["antigravity"], &[("role", "keep")]),
    )
    .unwrap();

    let library = Library {
        store: &store,
        releases: &releases,
    };
    let (project_builtins, empty, commit) = (builtins(), BTreeMap::new(), releases.commit());
    let req = UpdateRequest {
        template: "agent",
        source: "local",
        commit: &commit,
        values: &empty,
        project: &project_builtins,
    };

    let bare_update = plan_scoped_update(
        library,
        &project,
        &ScopedUpdate::plain(req, UpdateScope::Only(UpdateTo::Commit(commit.clone()))),
    )
    .unwrap_err();
    assert!(matches!(bare_update, UpdateError::Ambiguous(_)));

    let scoped = ScopedUpdate {
        request: req,
        scope: UpdateScope::Only(UpdateTo::Commit(commit.clone())),
        presets: vec!["claude".to_string()],
        instance_values: [("role".to_string(), "v2".to_string())].into(),
    };
    let updated = plan_scoped_update(library, &project, &scoped).unwrap();
    project.write_all(updated.write_plan()).unwrap();
    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# CLAUDE.md\nRole: v2\n"
    );
    assert_eq!(
        project.text("AGENTS.md").unwrap(),
        "# AGENTS.md\nRole: keep\n"
    );

    let bare_unapply = plan_unapplying(
        library,
        &project,
        &TakeOut::plain("agent", &project_builtins),
    )
    .unwrap_err();
    assert!(matches!(bare_unapply, UnapplyError::Ambiguous(_)));

    let claude_presets = ["claude".to_string()];
    let Unapplying::Others(taken) = plan_unapplying(
        library,
        &project,
        &TakeOut {
            template: "agent",
            presets: &claude_presets,
            project: &project_builtins,
        },
    )
    .unwrap() else {
        panic!("expected Others");
    };
    project.write_all(taken.write_plan()).unwrap();
    assert_eq!(project.text("CLAUDE.md"), None);
    assert_eq!(
        project.text("AGENTS.md").unwrap(),
        "# AGENTS.md\nRole: keep\n"
    );
    assert_eq!(project.text(".gitignore").unwrap(), "ctxm/tmp/\n");
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(
        history.file(".gitignore").unwrap().templates,
        ["agent(antigravity)"]
    );
}
