//! Scenarios of TSK-040: an unapply gives an original back with the executable flag it had
//! before the first apply (ADR-016), also after an update and with a lock that predates the record.

use crate::library::Library;
use std::collections::BTreeMap;

use super::{builtins, file, library, plan, write, CLAUDE_MD};
use crate::apply::ApplyRequest;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectFiles, WritePlan, LOCK_PATH};
use crate::library::tests::apply_at_commit::plan_first_in_any_commit;
use crate::library::tests::memory_store::MemoryStore;
use crate::unapply::{OriginalFlag, UnapplyChange};
use crate::update::{plan_update, UpdateRequest};

/// The library of `super`, whose CLAUDE.md fragment is executable.
fn executable_library() -> MemoryStore {
    library().with_executable("claude.md")
}

/// The user's plain CLAUDE.md, after `go` was applied from `library` at `commit`.
pub(super) fn applied_plain(library: &MemoryStore) -> MemoryProject {
    let mut project = MemoryProject::default();
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), false);
    apply(library, &mut project);
    project
}

fn apply(library: &MemoryStore, project: &mut MemoryProject) {
    let (builtins, values) = (builtins(), BTreeMap::new());
    let request = ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values: &values,
        project: &builtins,
    };
    let plan = plan_first_in_any_commit(library, project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
}

fn update(library: &MemoryStore, project: &mut MemoryProject) {
    let (builtins, values) = (builtins(), BTreeMap::new());
    let request = UpdateRequest {
        template: "go",
        source: "local",
        commit: "c2c2",
        values: &values,
        project: &builtins,
    };
    let plan = plan_update(Library::of(library), project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
}

#[test]
fn a_plain_original_made_executable_comes_back_plain() {
    let mut project = applied_plain(&executable_library());
    assert!(project.is_executable("CLAUDE.md"));

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert!(claude.executable_before);
    assert!(!claude.executable);
    assert_eq!(claude.original_flag, OriginalFlag::Recorded(false));
    assert!(claude.risks.is_empty());
    assert!(!project.is_executable("CLAUDE.md"));
}

#[test]
fn an_executable_original_stays_executable() {
    let mut project = MemoryProject::default();
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), true);
    apply(&library(), &mut project);

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert!(claude.executable);
    assert_eq!(claude.original_flag, OriginalFlag::Recorded(true));
}

#[test]
fn bytes_given_back_by_hand_are_still_restored_when_the_flag_is_not() {
    let mut project = applied_plain(&executable_library());
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), true);

    let plan = plan(&project);

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert!(!claude.executable);
}

#[test]
fn a_lock_that_predates_the_record_reads_and_keeps_the_files_own_flag() {
    let mut project = applied_plain(&executable_library());
    let lock = project.text(LOCK_PATH).unwrap();
    let old = lock.replace("version = 3", "version = 2");
    let old = old.replace("base_executable = false\n", "");
    write(&mut project, LOCK_PATH, old.as_bytes(), false);

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert_eq!(claude.original_flag, OriginalFlag::Unknown);
    assert!(claude.executable);
    assert!(project.is_executable("CLAUDE.md"));
}

#[test]
fn the_flag_recorded_at_the_first_apply_survives_an_update() {
    let mut project = applied_plain(&executable_library());
    let changed = executable_library().with_fragment_bytes("claude.md", b"# Rules\n\nBe kind.\n");
    update(&changed, &mut project);

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.original_flag, OriginalFlag::Recorded(false));
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(!project.is_executable("CLAUDE.md"));
}

#[test]
fn a_plain_original_the_user_made_executable_after_the_apply_stays_executable() {
    let mut project = applied_plain(&library());
    let applied = project.text("CLAUDE.md").unwrap();
    write(&mut project, "CLAUDE.md", applied.as_bytes(), true);

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert!(claude.executable);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(project.is_executable("CLAUDE.md"));
}

#[test]
fn an_executable_original_the_user_made_plain_after_the_apply_stays_plain() {
    let mut project = MemoryProject::default();
    write(&mut project, "CLAUDE.md", CLAUDE_MD.as_bytes(), true);
    apply(&library(), &mut project);
    let applied = project.text("CLAUDE.md").unwrap();
    let plain = FileChange::restore_plain("CLAUDE.md", applied.into_bytes());
    project
        .write_all(&WritePlan::new(vec![plain]).unwrap())
        .unwrap();

    let plan = plan(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(claude.change, UnapplyChange::Restore);
    assert!(!claude.executable);
    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD);
    assert!(!project.is_executable("CLAUDE.md"));
}
