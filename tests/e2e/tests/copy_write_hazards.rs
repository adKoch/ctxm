//! Hazards on the write path: locks, symlinks, detached and bare repositories, hand-made plans (TSK-022).

use ctxm_core::library::Library;
use ctxm_core::library::{CopyPlan, LibraryWriter, NewFragment, WriteError};
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::copy_support::{assert_unchanged, plan_for_my_game, snapshot};
use ctxm_library_git::GitLibrary;

#[test]
fn a_held_index_lock_fails_cleanly_with_nothing_left_behind() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    std::fs::write(library.path().join(".git/index.lock"), b"").unwrap();
    let before = snapshot(&library);
    assert!(opened.store_copy(&plan).is_err());
    std::fs::remove_file(library.path().join(".git/index.lock")).unwrap();
    assert_unchanged(&library, &before);
}

#[test]
fn a_detached_head_is_refused() {
    let (library, commit) = claude_workflow_library();
    library
        .repository()
        .set_head_detached(git2::Oid::from_str(&commit).unwrap())
        .unwrap();
    let opened = library.open();
    let plan = plan_for_my_game(&opened);
    let before = snapshot(&library);
    assert_eq!(opened.store_copy(&plan), Err(WriteError::DetachedHead));
    assert_unchanged(&library, &before);
}

#[test]
fn a_plan_that_was_not_composed_by_the_core_cannot_escape_the_library() {
    let (library, _) = claude_workflow_library();
    let opened = library.open();
    let before = snapshot(&library);
    for path in [
        "../../escape.md",
        "/tmp/abs.md",
        "a\\..\\b",
        "",
        "x/../../y",
        ".git/hooks/pre-commit",
        "a/./b",
    ] {
        let plan = CopyPlan {
            template: "evil".to_string(),
            manifest: String::new(),
            fragments: vec![NewFragment {
                path: path.to_string(),
                bytes: b"x".to_vec(),
                executable: false,
            }],
            message: "evil".to_string(),
        };
        let stored = opened.store_copy(&plan);
        assert!(stored.is_err(), "{path:?} was stored");
        assert_unchanged(&library, &before);
    }
    assert!(!library.path().join("../escape.md").exists());
}

#[test]
fn a_bare_library_gets_the_commit_only() {
    let (library, commit) = claude_workflow_library();
    let bare_dir = tempfile::tempdir().unwrap();
    let url = library.path().to_string_lossy().to_string();
    git2::build::RepoBuilder::new()
        .bare(true)
        .clone(&url, bare_dir.path())
        .expect("bare clone");
    let opened = GitLibrary::open(bare_dir.path()).expect("opens bare");
    let plan = plan_for_my_game(&opened);
    let id = opened.store_copy(&plan).expect("stores");
    let reopened = GitLibrary::open_at(bare_dir.path(), &id).expect("opens at new");
    assert_ne!(reopened.commit(), commit);
    assert!(ctxm_core::library::flatten(Library::of(&reopened), "my-game").is_ok());
}

#[test]
fn a_copy_commits_when_the_repository_has_no_user_of_its_own() {
    let (library, _) = claude_workflow_library();
    let mut config = library
        .repository()
        .config()
        .unwrap()
        .open_level(git2::ConfigLevel::Local)
        .unwrap();
    let _ = config.remove("user.name");
    let _ = config.remove("user.email");
    let opened = library.open();
    let id = opened
        .store_copy(&plan_for_my_game(&opened))
        .expect("stores");
    let commit = library
        .repository()
        .find_commit(git2::Oid::from_str(&id).unwrap())
        .unwrap();
    assert!(!commit.committer().name().unwrap_or("").is_empty());
}
