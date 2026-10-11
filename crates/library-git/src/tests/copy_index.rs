//! The index and `HEAD` around a copy: a long-lived library must see what others did, and a failed
//! write must leave no trace in the cached index (review round 1).

use ctxm_core::library::{LibraryWriter, WriteError};

use super::builder::TestRepository;
use super::copy_commit::plan_for;

#[test]
fn a_change_staged_elsewhere_after_the_index_was_first_loaded_stays_staged() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();
    let plan = plan_for(&library, "my-game", &["rust"]);
    repository.write("local/templates/my-game/template.toml", "in the way");
    assert!(library.store_copy(&plan).is_err());
    std::fs::remove_file(
        repository
            .path()
            .join("local/templates/my-game/template.toml"),
    )
    .unwrap();
    repository.write("user-staged.txt", "staged by the user");
    repository.stage("user-staged.txt");

    library.store_copy(&plan).unwrap();

    assert_eq!(repository.status(), ["user-staged.txt Status(INDEX_NEW)"]);
}

#[test]
fn a_path_staged_elsewhere_after_the_index_was_loaded_refuses_the_copy() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();
    let plan = plan_for(&library, "my-game", &["rust"]);
    let first = plan_for(&library, "other", &["game"]);
    library.store_copy(&first).unwrap();
    repository.write("local/templates/my-game/template.toml", "staged");
    repository.stage("local/templates/my-game/template.toml");
    // Gone from disk, so only the index can still refuse the copy.
    std::fs::remove_file(
        repository
            .path()
            .join("local/templates/my-game/template.toml"),
    )
    .unwrap();

    let error = library.store_copy(&plan).unwrap_err();

    assert!(matches!(error, WriteError::Occupied(_)));
}

#[test]
fn a_locked_index_fails_the_copy_and_leaves_nothing_for_the_next_one() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();
    let first = plan_for(&library, "first", &["rust"]);
    let second = plan_for(&library, "second", &["game"]);
    let lock = repository.path().join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    let files_before = repository.working_files();

    assert!(matches!(
        library.store_copy(&first),
        Err(WriteError::Failed(_))
    ));
    assert_eq!(repository.working_files(), files_before);
    std::fs::remove_file(&lock).unwrap();
    library.store_copy(&second).unwrap();

    assert!(repository.status().is_empty(), "{:?}", repository.status());
    assert!(!repository
        .working_files()
        .iter()
        .any(|path| path.contains("/first")));
    library.store_copy(&first).unwrap();
    assert!(repository.status().is_empty());
}

#[test]
fn a_detached_head_is_refused_and_nothing_is_written() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();
    let plan = plan_for(&library, "my-game", &["rust"]);
    let head = repository.head_id();
    repository
        .repository
        .set_head_detached(head.parse().unwrap())
        .unwrap();
    let files_before = repository.working_files();

    let error = library.store_copy(&plan).unwrap_err();

    assert_eq!(error, WriteError::DetachedHead);
    assert_eq!(repository.head_id(), head);
    assert_eq!(repository.working_files(), files_before);
}
