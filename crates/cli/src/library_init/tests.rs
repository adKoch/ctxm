use ctxm_library_git::GitLibrary;

use super::*;

#[test]
fn a_new_library_opens_with_one_commit_and_no_templates() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("library");
    initialise(&path).unwrap();
    let repository = Repository::open(&path).unwrap();
    let mut walk = repository.revwalk().unwrap();
    walk.push_head().unwrap();
    assert_eq!(walk.count(), 1);
    let library = GitLibrary::open(&path).unwrap();
    assert_eq!(
        ctxm_core::library::LibraryStore::list_templates(&library),
        Ok(vec![])
    );
}

#[test]
fn an_empty_folder_is_accepted() {
    let directory = tempfile::tempdir().unwrap();
    assert!(initialise(directory.path()).is_ok());
}

#[test]
fn a_second_init_refuses_and_changes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    initialise(directory.path()).unwrap();
    let head = Repository::open(directory.path())
        .unwrap()
        .head()
        .unwrap()
        .target();
    let error = initialise(directory.path()).unwrap_err();
    assert!(matches!(error, CliError::LibraryExists { .. }));
    let after = Repository::open(directory.path())
        .unwrap()
        .head()
        .unwrap()
        .target();
    assert_eq!(head, after);
}

#[test]
fn a_folder_with_files_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("notes.txt"), "mine").unwrap();
    assert!(initialise(directory.path()).is_err());
    assert!(!directory.path().join(".git").exists());
}
