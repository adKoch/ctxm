//! Nothing is read, written or removed through a symlink, in the project or in `.ctxm/`.

use ctxm_core::history::{FileChange, ProjectError, ProjectFiles};

use super::project::{plan, write, Entry, TestProject};

fn assert_refused_and_unchanged(project: &TestProject, changes: Vec<FileChange>, path: &str) {
    let before = project.snapshot();
    let error = project.adapter().write_all(&plan(changes)).unwrap_err();
    assert_eq!(error, ProjectError::ThroughSymlink(path.to_string()));
    assert_eq!(project.snapshot(), before);
}

fn nothing_outside(project: &TestProject) -> bool {
    std::fs::read_dir(project.outside.path())
        .unwrap()
        .next()
        .is_none()
}

#[test]
fn a_folder_link_that_leads_outside_the_project_is_refused() {
    let project = TestProject::new();
    project.link("docs", project.outside.path());

    let changes = vec![write("a.md", "A"), write("docs/x.md", "X")];
    assert_refused_and_unchanged(&project, changes, "docs/x.md");

    assert!(nothing_outside(&project));
}

#[test]
fn a_linked_history_folder_is_refused() {
    let project = TestProject::new();
    project.link(".ctxm", project.outside.path());

    let changes = vec![write("a.md", "A"), write(".ctxm/ctxm.lock", "lock")];
    assert_refused_and_unchanged(&project, changes, ".ctxm/ctxm.lock");

    assert!(nothing_outside(&project));
}

#[test]
fn a_history_folder_linked_to_the_project_itself_is_refused() {
    let project = TestProject::new();
    project.link(".ctxm", project.project.path());

    let changes = vec![write(".ctxm/ctxm.lock", "lock")];
    assert_refused_and_unchanged(&project, changes, ".ctxm/ctxm.lock");
}

#[test]
fn a_link_inside_the_project_to_stored_copies_is_refused() {
    let project = TestProject::new();
    project.put(".ctxm/base/x.md", "stored");
    project.link("docs", &project.path(".ctxm/base"));

    assert_refused_and_unchanged(&project, vec![write("docs/x.md", "X")], "docs/x.md");

    assert_eq!(project.text(".ctxm/base/x.md"), "stored");
}

#[test]
fn a_managed_file_that_is_a_link_is_neither_replaced_nor_removed() {
    let project = TestProject::new();
    project.put("AGENTS.md", "agents");
    project.link("CLAUDE.md", std::path::Path::new("AGENTS.md"));

    assert_refused_and_unchanged(&project, vec![write("CLAUDE.md", "C")], "CLAUDE.md");
    assert_refused_and_unchanged(&project, vec![FileChange::remove("CLAUDE.md")], "CLAUDE.md");

    assert!(matches!(project.snapshot()["CLAUDE.md"], Entry::Link(_)));
}

#[test]
fn a_dangling_link_is_refused_and_survives() {
    let project = TestProject::new();
    project.link("CLAUDE.md", &project.outside.path().join("missing"));

    assert_refused_and_unchanged(&project, vec![write("CLAUDE.md", "C")], "CLAUDE.md");
}

#[test]
fn reading_through_a_link_is_refused_even_for_a_link_to_a_file_outside() {
    let project = TestProject::new();
    std::fs::write(project.outside.path().join("secret"), "secret").unwrap();
    project.link("CLAUDE.md", &project.outside.path().join("secret"));
    project.link("docs", project.outside.path());

    let adapter = project.adapter();

    let file = adapter.read("CLAUDE.md").unwrap_err();
    let below_folder = adapter.read("docs/secret").unwrap_err();
    assert_eq!(file, ProjectError::ThroughSymlink("CLAUDE.md".into()));
    assert_eq!(
        below_folder,
        ProjectError::ThroughSymlink("docs/secret".into())
    );
}
