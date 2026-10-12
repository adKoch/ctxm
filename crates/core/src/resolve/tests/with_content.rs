//! Scenarios of TSK-046: resolving with content the user wrote writes the file and the lock in
//! one plan and refuses what `ctxm resolve` refuses. Its review: `content_review`.

use super::{conflicted_paths, conflicted_project, MARKED};
use crate::apply::ChangeKind;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{FileChange, ProjectError, ProjectFiles, WritePlan, LOCK_PATH};
use crate::resolve::{plan_resolve, plan_resolve_with_content, Marker, ResolveError, ResolvePlan};
use crate::status::{project_status, FileState};

pub(super) const FIXED: &[u8] = b"# Rules\nUse make and nix.\n";

fn changed_paths(plan: &ResolvePlan) -> Vec<&str> {
    let changes = plan.write_plan().changes().iter();
    changes.map(|change| change.path.as_str()).collect()
}

fn removed(mut project: MemoryProject, path: &str) -> MemoryProject {
    let plan = WritePlan::new(vec![FileChange::remove(path)]).unwrap();
    project.write_all(&plan).unwrap();
    project
}

/// The project with `bytes` at `path`; `executable` sets the file's bit.
pub(super) fn written(
    mut project: MemoryProject,
    path: &str,
    bytes: &[u8],
    executable: bool,
) -> MemoryProject {
    let change = FileChange::write(path, bytes.to_vec(), executable);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
    project
}

#[test]
fn the_content_and_the_lock_are_written_in_one_plan() {
    let mut project = conflicted_project();

    let plan = plan_resolve_with_content(&project, "a.md", FIXED).unwrap();

    assert_eq!(plan.change(), ChangeKind::Modify);
    assert_eq!(changed_paths(&plan), [LOCK_PATH, "a.md"]);
    assert_eq!(plan.before().unwrap().bytes, MARKED.as_bytes());
    assert_eq!(plan.content(), Some(FIXED));
    assert_eq!(plan.conflicts_left(), 1);
    project.write_all(plan.write_plan()).unwrap();
    assert_eq!(project.text("a.md").unwrap().as_bytes(), FIXED);
    assert_eq!(conflicted_paths(&project), ["b.md"]);
    let status = project_status(&project).unwrap().unwrap();
    assert_eq!(status.files[0].state, FileState::Modified);
}

#[test]
fn nothing_is_written_when_a_step_fails() {
    let project = conflicted_project();
    let plan = plan_resolve_with_content(&project, "a.md", FIXED).unwrap();
    let mut read_only = project.with_read_only("a.md");

    assert!(read_only.write_all(plan.write_plan()).is_err());

    assert_eq!(conflicted_paths(&read_only), ["a.md", "b.md"]);
    assert_eq!(read_only.text("a.md").unwrap(), MARKED);
}

#[test]
fn content_with_a_marker_is_refused_naming_the_line_whatever_the_disk_holds() {
    let project = conflicted_project().with_file("a.md", "fixed on disk\n");

    let error =
        plan_resolve_with_content(&project, "a.md", b"one\ntwo ||||||| original\n").unwrap_err();

    let marker = Marker {
        line: 2,
        text: "||||||| original",
    };
    let expected = ResolveError::MarkersLeft {
        path: "a.md".to_string(),
        marker,
    };
    assert_eq!(error, expected);
    assert!(error.to_string().contains("on line 2"), "{error}");
}

#[test]
fn clean_content_resolves_a_file_whose_disk_copy_still_has_markers() {
    let project = conflicted_project();

    assert!(plan_resolve(&project, "a.md").is_err());
    assert!(plan_resolve_with_content(&project, "a.md", FIXED).is_ok());
}

#[test]
fn content_equal_to_the_file_on_disk_writes_only_the_lock() {
    let project = conflicted_project().with_file("a.md", "fixed\n");

    let plan = plan_resolve_with_content(&project, "a.md", b"fixed\n").unwrap();

    assert_eq!(plan.change(), ChangeKind::Unchanged);
    assert_eq!(plan.content(), None);
    assert_eq!(changed_paths(&plan), [LOCK_PATH]);
    assert!(plan.risks().is_empty());
}

#[test]
fn without_content_only_the_lock_is_written_and_a_missing_file_stays_deleted() {
    let project = removed(conflicted_project(), "a.md");

    let plan = plan_resolve(&project, "a.md").unwrap();

    assert_eq!(plan.change(), ChangeKind::Unchanged);
    assert_eq!(plan.before(), None);
    assert!(!plan.executable());
    assert_eq!(changed_paths(&plan), [LOCK_PATH]);
}

#[test]
fn refusals_come_in_the_order_ctxm_resolve_gives_them() {
    let project = conflicted_project();
    let unmanaged = MemoryProject::default().with_file("a.md", "mine\n");
    let linked = conflicted_project().with_symlink("a.md");
    let not_listed = ResolveError::NotListed("./a.md".to_string());
    let not_conflicted = ResolveError::NotConflicted("c.md".to_string());
    let unreadable = ResolveError::Unreadable(ProjectError::ThroughSymlink("a.md".to_string()));

    let cases = [
        (&unmanaged, "a.md", ResolveError::NotManaged),
        (&project, "./a.md", not_listed),
        (&project, "c.md", not_conflicted),
        (&linked, "a.md", unreadable),
    ];
    for (files, path, expected) in cases {
        let error = plan_resolve_with_content(files, path, b"<<<<<<< ours\n").unwrap_err();
        assert_eq!(error, expected);
    }
}
