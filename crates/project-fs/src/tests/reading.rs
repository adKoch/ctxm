//! What `read` returns and refuses.

use ctxm_core::history::{ProjectError, ProjectFile, ProjectFiles};

use super::project::TestProject;

#[test]
fn a_file_is_read_with_its_bytes() {
    let project = TestProject::new();
    project.put(".ctxm/ctxm.lock", "version = 1\n");

    let file = project.adapter().read(".ctxm/ctxm.lock").unwrap();

    let expected = ProjectFile {
        bytes: b"version = 1\n".to_vec(),
        executable: false,
    };
    assert_eq!(file, Some(expected));
}

#[test]
fn a_missing_file_and_a_missing_folder_read_as_nothing() {
    let project = TestProject::new();
    let adapter = project.adapter();

    assert_eq!(adapter.read("CLAUDE.md").unwrap(), None);
    assert_eq!(adapter.read("no/such/file.md").unwrap(), None);
}

#[test]
fn a_folder_is_not_a_file() {
    let project = TestProject::new();
    project.put("docs/a.md", "a");

    let error = project.adapter().read("docs").unwrap_err();

    assert_eq!(error, ProjectError::NotAFile("docs".into()));
}

#[test]
fn a_path_through_a_file_is_not_a_file() {
    let project = TestProject::new();
    project.put("docs", "a file");

    let error = project.adapter().read("docs/a.md").unwrap_err();

    assert_eq!(error, ProjectError::NotAFile("docs/a.md".into()));
}

#[test]
fn a_path_that_is_not_canonical_is_unsafe() {
    let project = TestProject::new();

    let error = project.adapter().read("../outside").unwrap_err();

    assert!(matches!(error, ProjectError::UnsafePath { .. }));
}

#[test]
fn a_file_that_cannot_be_read_says_read_and_names_it() {
    let project = TestProject::new();
    project.put("b.md", "b");
    project.set_mode("b.md", 0o000);

    let error = project.adapter().read("b.md").unwrap_err();

    assert!(matches!(error, ProjectError::ReadFailed { ref path, .. } if path == "b.md"));
    let message = error.to_string();
    assert!(message.starts_with("could not read `b.md`: "), "{message}");
    assert!(!message.contains("write"), "{message}");
}

#[test]
fn a_folder_that_cannot_be_searched_says_read() {
    let project = TestProject::new();
    project.put(".ctxm/ctxm.lock", "version = 1\n");
    project.set_mode(".ctxm", 0o000);

    let error = project.adapter().read(".ctxm/ctxm.lock").unwrap_err();
    project.set_mode(".ctxm", 0o755);

    let lock = ".ctxm/ctxm.lock";
    assert!(matches!(error, ProjectError::ReadFailed { ref path, .. } if path == lock));
}
