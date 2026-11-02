//! A save of an authored template that fails, or meets a library in an odd state (TSK-082): the
//! library, its working tree and its index stay as they were, and a later save still works.

use ctxm_core::library::{LibraryWriter, WriteError};

use super::author_support::{notes_plan, rust_edit_plan, snapshot, HOOK, RUST, RUSTFMT};
use super::builder::TestRepository;

#[test]
fn a_locked_index_fails_the_save_and_leaves_nothing_behind() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let library = repository.library();
    let plan = rust_edit_plan(&repository);
    let lock = repository.path().join(".git/index.lock");
    std::fs::write(&lock, "").unwrap();
    let before = snapshot(&repository);

    let error = library.store_template(&plan, &read_at).unwrap_err();

    assert!(matches!(error, WriteError::Failed(_)), "{error:?}");
    assert_eq!(snapshot(&repository), before);
    std::fs::remove_file(&lock).unwrap();
    library.store_template(&plan, &read_at).unwrap();
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

/// A held branch lock makes the commit itself fail after the files and the index were written.
#[test]
fn a_failed_commit_puts_back_the_files_and_the_index() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let branch = repository.repository.head().unwrap();
    let reference = branch.name().unwrap().to_string();
    let lock = repository.path().join(format!(".git/{reference}.lock"));
    std::fs::write(&lock, "").unwrap();
    let before = snapshot(&repository);

    let error = repository
        .library()
        .store_template(&rust_edit_plan(&repository), &read_at)
        .unwrap_err();

    assert!(matches!(error, WriteError::Failed(_)), "{error:?}");
    std::fs::remove_file(&lock).unwrap();
    assert_eq!(snapshot(&repository), before);
    assert!(!repository.path().join(HOOK).exists());
    assert!(repository.path().join(RUSTFMT).exists());
}

#[test]
fn a_detached_head_is_refused_and_nothing_is_written() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let plan = notes_plan(&repository);
    repository
        .repository
        .set_head_detached(read_at.parse().unwrap())
        .unwrap();
    let before = snapshot(&repository);

    let error = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap_err();

    assert_eq!(error, WriteError::DetachedHead);
    assert_eq!(snapshot(&repository), before);
}

/// The library's handle loaded the index before another handle staged a file; the save must
/// not drop that file from the index.
#[test]
fn a_change_staged_elsewhere_after_the_index_was_loaded_stays_staged() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let library = repository.library();
    let plan = rust_edit_plan(&repository);
    repository.write(HOOK, "in the way\n");
    assert!(library.store_template(&plan, &read_at).is_err());
    std::fs::remove_file(repository.path().join(HOOK)).unwrap();
    // Past the racy-clean window, so only a reload can show the other handle's entry.
    std::thread::sleep(std::time::Duration::from_secs(1));
    repository.write("user-staged.txt", "staged by the user");
    repository.stage("user-staged.txt");

    library.store_template(&plan, &read_at).unwrap();

    assert_eq!(repository.status(), ["user-staged.txt Status(INDEX_NEW)"]);
}

#[test]
fn a_crlf_fragment_under_autocrlf_is_checked_out_clean() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let mut config = repository.repository.config().unwrap();
    config.set_bool("core.autocrlf", true).unwrap();
    let mut plan = rust_edit_plan(&repository);
    plan.writes[0].bytes = b"# Rust\r\nwith CRLF\r\n".to_vec();

    let commit = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap();

    assert_ne!(commit, read_at);
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

#[test]
fn a_plan_the_core_did_not_make_is_refused_and_nothing_is_written() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let before = snapshot(&repository);
    let malformed = |change: fn(&mut ctxm_core::library::AuthorPlan)| {
        let mut plan = rust_edit_plan(&repository);
        change(&mut plan);
        repository.library().store_template(&plan, &read_at)
    };

    let outside = malformed(|plan| plan.removals = vec!["claude/workflow.md".to_string()]);
    let escaping = malformed(|plan| plan.writes[0].path = "../templates/x.toml".to_string());
    let into_git = malformed(|plan| plan.writes[0].path = "rust/.git/config".to_string());

    for refused in [outside, escaping, into_git] {
        assert!(matches!(refused, Err(WriteError::Failed(_))), "{refused:?}");
    }
    assert_eq!(snapshot(&repository), before);
}

#[test]
fn a_new_template_over_an_existing_one_is_refused_as_occupied() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let mut plan = notes_plan(&repository);
    plan.template = "rust".to_string();
    plan.writes.clear();

    let error = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap_err();

    assert_eq!(error, WriteError::Occupied(RUST.to_string()));
}
