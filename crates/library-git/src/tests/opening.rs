use tempfile::TempDir;

use crate::{GitLibrary, OpenError};

use super::builder::TestRepository;

#[test]
fn a_path_that_is_not_a_repository_is_named_in_the_error() {
    let directory = TempDir::new().unwrap();

    let error = GitLibrary::open(directory.path()).err().unwrap();

    assert!(matches!(error, OpenError::NotARepository { .. }));
    assert!(error
        .to_string()
        .contains(&directory.path().display().to_string()));
}

#[test]
fn a_missing_path_is_named_in_the_error() {
    let missing = TempDir::new().unwrap().path().join("gone");

    let error = GitLibrary::open(&missing).err().unwrap();

    assert!(error.to_string().contains(&missing.display().to_string()));
}

#[test]
fn a_commit_that_does_not_exist_is_named_in_the_error() {
    let repository = TestRepository::from_fixtures();
    let unknown = "0123456789abcdef0123456789abcdef01234567";

    let error = GitLibrary::open_at(repository.path(), unknown)
        .err()
        .unwrap();

    assert!(matches!(error, OpenError::UnknownCommit { .. }));
    assert!(error.to_string().contains(unknown));
}

#[test]
fn a_repository_without_commits_has_no_current_commit() {
    let repository = TestRepository::empty();

    let error = GitLibrary::open(repository.path()).err().unwrap();

    assert!(matches!(error, OpenError::UnknownCommit { .. }));
}

#[test]
fn an_abbreviated_commit_id_pins_the_commit() {
    let repository = TestRepository::from_fixtures();
    let full = repository.library().commit();

    let library = repository.library_at(&full[..10]);

    assert_eq!(library.commit(), full);
}
