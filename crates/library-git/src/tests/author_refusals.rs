//! Saves of an authored template that are refused (TSK-082): a library that moved on, and the
//! user's uncommitted work on a path the save would change or remove. Nothing is written, and
//! the user's work stays.

use ctxm_core::library::{LibraryWriter, WriteError};

use super::author_support::{notes_plan, rust_edit_plan, snapshot, HOOK, RUSTFMT, RUST_CLAUDE};
use super::builder::TestRepository;

/// Stores the edit of `rust` planned on the fixture library, read at its first commit.
fn store_rust_edit(repository: &TestRepository, read_at: &str) -> Result<String, WriteError> {
    repository
        .library()
        .store_template(&rust_edit_plan(repository), read_at)
}

/// Refuses as `Unsaved(path)` and leaves everything as it was.
fn assert_refused_as_unsaved(repository: &TestRepository, read_at: &str, path: &str) {
    let before = snapshot(repository);

    let error = store_rust_edit(repository, read_at).unwrap_err();

    assert_eq!(error, WriteError::Unsaved(path.to_string()));
    assert!(error.to_string().contains("not committed"), "{error}");
    assert_eq!(snapshot(repository), before);
}

#[test]
fn a_save_read_before_the_library_moved_on_is_refused() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let plan = rust_edit_plan(&repository);
    repository.write("local/fragments/later.md", "later");
    let current = repository.commit_all("someone else");
    let before = snapshot(&repository);

    let error = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap_err();

    assert_eq!(error, WriteError::Stale { read_at, current });
    assert!(error.to_string().contains("changed since it was read"));
    assert_eq!(snapshot(&repository), before);
}

#[test]
fn an_edited_fragment_the_save_would_change_is_refused_and_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write(RUST_CLAUDE, "# my own words\n");

    assert_refused_as_unsaved(&repository, &read_at, RUST_CLAUDE);
    assert_eq!(repository.read(RUST_CLAUDE), "# my own words\n");
}

#[test]
fn an_edited_fragment_the_save_would_remove_is_refused_and_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write(RUSTFMT, "edition = \"2024\"\n");

    assert_refused_as_unsaved(&repository, &read_at, RUSTFMT);
}

#[test]
fn a_staged_change_is_refused_even_when_the_disk_was_reverted() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let committed = repository.read(RUST_CLAUDE);
    repository.write(RUST_CLAUDE, "# staged\n");
    repository.stage(RUST_CLAUDE);
    repository.write(RUST_CLAUDE, &committed);

    assert_refused_as_unsaved(&repository, &read_at, RUST_CLAUDE);
}

#[test]
fn an_untracked_file_on_a_new_path_is_refused_and_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write(HOOK, "my own hook\n");

    assert_refused_as_unsaved(&repository, &read_at, HOOK);
    assert_eq!(repository.read(HOOK), "my own hook\n");
}

#[test]
fn a_staged_file_on_a_new_path_is_refused_even_when_gone_from_disk() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write(HOOK, "staged hook\n");
    repository.stage(HOOK);
    std::fs::remove_file(repository.path().join(HOOK)).unwrap();

    assert_refused_as_unsaved(&repository, &read_at, HOOK);
}

#[cfg(unix)]
#[test]
fn a_symlink_in_place_of_a_fragment_is_refused_and_its_target_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let committed = repository.read(RUST_CLAUDE);
    repository.write("elsewhere.md", &committed);
    std::fs::remove_file(repository.path().join(RUST_CLAUDE)).unwrap();
    repository.symlink(RUST_CLAUDE, "../../../elsewhere.md");

    assert_refused_as_unsaved(&repository, &read_at, RUST_CLAUDE);
    assert_eq!(repository.read("elsewhere.md"), committed);
}

#[cfg(unix)]
#[test]
fn a_fragment_made_executable_by_the_user_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let target = repository.path().join(RUST_CLAUDE);
    let mode = std::fs::metadata(&target).unwrap().permissions().mode();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(mode | 0o100)).unwrap();

    assert_refused_as_unsaved(&repository, &read_at, RUST_CLAUDE);
}

#[test]
fn the_users_work_on_other_paths_survives_a_save() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write("local/fragments/game/design.md", "my edit\n");
    repository.write("staged.txt", "staged\n");
    repository.stage("staged.txt");
    repository.write("untracked/notes.txt", "mine\n");
    let status = repository.status();

    repository
        .library()
        .store_template(&notes_plan(&repository), &read_at)
        .unwrap();

    assert_eq!(repository.status(), status);
    assert_eq!(
        repository.read("local/fragments/game/design.md"),
        "my edit\n"
    );
}
