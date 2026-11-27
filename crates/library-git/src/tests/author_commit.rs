//! An authored template stored as one commit (TSK-082, ADR-019 §2–3): a new one with its files, an
//! edit that changes only its own, both checked out clean.

use ctxm_core::library::Library;
use ctxm_core::library::{flatten, LibraryStore, LibraryWriter};
use git2::FileMode;

use super::author_support::{
    changed_paths, notes_plan, rust_edit_plan, HOOK, RUST, RUSTFMT, RUST_CLAUDE,
};
use super::builder::TestRepository;
use crate::GitLibrary;

const NOTES: &str = "local/templates/notes/template.toml";
const NOTES_MD: &str = "local/fragments/notes/NOTES.md";
const NOTES_HOOK: &str = "local/fragments/notes/hooks/check.sh";

fn mode_at(repository: &TestRepository, commit: &str, path: &str) -> i32 {
    let commit = repository
        .repository
        .find_commit(commit.parse().unwrap())
        .unwrap();
    let tree = commit.tree().unwrap();
    tree.get_path(std::path::Path::new(path))
        .unwrap()
        .filemode()
}

#[test]
fn a_new_template_is_one_commit_with_its_template_toml_and_fragments() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let plan = notes_plan(&repository);

    let commit = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap();

    let (parents, message) = repository.commit_details(&commit);
    assert_eq!(parents, std::slice::from_ref(&read_at));
    assert_eq!(message, "Create template notes");
    let expected = [NOTES_MD, NOTES_HOOK, NOTES];
    assert_eq!(changed_paths(&repository, &read_at, &commit), expected);
    assert_eq!(repository.read(NOTES), plan.manifest);
    assert!(repository.status().is_empty(), "{:?}", repository.status());
    let library = repository.library_at(&commit);
    assert!(library
        .list_templates()
        .unwrap()
        .contains(&"notes".to_string()));
    let flattened = flatten(Library::of(&library), "notes").unwrap();
    assert_eq!(flattened.entries.len(), 5);
}

#[test]
fn an_executable_fragment_keeps_its_bit_in_the_commit_the_index_and_on_disk() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();

    let commit = repository
        .library()
        .store_template(&notes_plan(&repository), &read_at)
        .unwrap();

    let executable = i32::from(FileMode::BlobExecutable);
    assert_eq!(mode_at(&repository, &commit, NOTES_HOOK), executable);
    assert_eq!(
        mode_at(&repository, &commit, NOTES_MD),
        i32::from(FileMode::Blob)
    );
    assert!(repository.status().is_empty(), "{:?}", repository.status());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &str| {
            let found = std::fs::metadata(repository.path().join(path)).unwrap();
            found.permissions().mode()
        };
        let (hook, plain) = (mode(NOTES_HOOK), mode(NOTES_MD));
        assert_eq!(hook, plain | (plain & 0o444) >> 2);
    }
}

#[test]
fn an_edit_is_one_commit_that_changes_only_its_own_files() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let plan = rust_edit_plan(&repository);
    assert_eq!(plan.removals, ["rust/rustfmt.toml"]);
    let workflow = repository.read("local/fragments/claude/workflow.md");

    let commit = repository
        .library()
        .store_template(&plan, &read_at)
        .unwrap();

    let (_, message) = repository.commit_details(&commit);
    assert_eq!(message, "Change template rust");
    let expected = [RUST, RUST_CLAUDE, HOOK, RUSTFMT];
    let mut expected = expected.map(str::to_string).to_vec();
    expected.sort();
    assert_eq!(changed_paths(&repository, &read_at, &commit), expected);
    assert_eq!(repository.read(RUST_CLAUDE), "# Rust, edited\n");
    assert!(!repository.path().join(RUSTFMT).exists());
    assert_eq!(
        repository.read("local/fragments/claude/workflow.md"),
        workflow
    );
    assert!(repository.status().is_empty(), "{:?}", repository.status());
    assert!(flatten(Library::of(&repository.library_at(&commit)), "game").is_ok());
}

#[test]
fn a_removal_takes_the_folders_it_leaves_empty() {
    let repository = TestRepository::from_fixtures();
    let first = repository
        .library()
        .store_template(&rust_edit_plan(&repository), &repository.head_id())
        .unwrap();
    let mut plan = rust_edit_plan(&repository);
    plan.writes
        .retain(|write| write.path != "rust/hooks/check.sh");
    plan.removals = vec!["rust/hooks/check.sh".to_string()];
    plan.manifest_changed = false;

    repository.library().store_template(&plan, &first).unwrap();

    assert!(!repository
        .path()
        .join("local/fragments/rust/hooks")
        .exists());
    assert!(repository.path().join(RUST_CLAUDE).exists());
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

#[test]
fn a_plan_that_changes_nothing_makes_no_commit() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let first = repository
        .library()
        .store_template(&rust_edit_plan(&repository), &read_at)
        .unwrap();
    let again = rust_edit_plan(&repository);
    assert!(again.changes_nothing());

    let commit = repository.library().store_template(&again, &first).unwrap();

    assert_eq!(commit, first);
    assert_eq!(repository.commit_count(), 2);
}

#[test]
fn a_bare_library_gets_the_commit_without_a_working_tree() {
    let source = TestRepository::from_fixtures();
    let plan = rust_edit_plan(&source);
    let bare = tempfile::TempDir::new().unwrap();
    let url = source.path().to_str().unwrap();
    git2::build::RepoBuilder::new()
        .bare(true)
        .clone(url, bare.path())
        .unwrap();
    let library = GitLibrary::open(bare.path()).unwrap();

    let commit = library.store_template(&plan, &library.commit()).unwrap();

    let reopened = GitLibrary::open_at(bare.path(), &commit).unwrap();
    let text = reopened.read_template("rust").unwrap();
    assert_eq!(text.as_deref(), Some(plan.manifest.as_str()));
    assert!(!reopened.fragment_exists("rust/rustfmt.toml").unwrap());
}
