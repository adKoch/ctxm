//! A template's description changed as one commit (TSK-070): only its `template.toml` changes,
//! a library that moved on is refused, and the user's uncommitted work is never overwritten.

use ctxm_core::library::{LibraryStore, LibraryWriter, Manifest, WriteError};

use super::builder::TestRepository;
use crate::GitLibrary;

const RUST: &str = "local/templates/rust/template.toml";
const NEW: &str =
    "# Rust\n\nThe base workflow, plus:\n- `cargo test`\n- \"quotes\" and \u{202E}hidden\n";

/// Saves `NEW` as the description of `rust`, read at `read_at`.
fn save_new(repository: &TestRepository, read_at: &str) -> Result<String, WriteError> {
    repository.library().store_description("rust", read_at, NEW)
}

fn description_at(repository: &TestRepository, commit: &str) -> Option<String> {
    rust_description(&repository.library_at(commit))
}

fn rust_description(library: &GitLibrary) -> Option<String> {
    let text = library.read_template("rust").unwrap()?;
    Manifest::parse("rust", &text).unwrap().description
}

/// The paths that differ between two commits.
fn changed_paths(repository: &TestRepository, from: &str, to: &str) -> Vec<String> {
    let tree = |id: &str| {
        let commit = repository
            .repository
            .find_commit(id.parse().unwrap())
            .unwrap();
        commit.tree().unwrap()
    };
    let diff = repository
        .repository
        .diff_tree_to_tree(Some(&tree(from)), Some(&tree(to)), None)
        .unwrap();
    let path = |delta: git2::DiffDelta<'_>| delta.new_file().path().unwrap().display().to_string();
    diff.deltas().map(path).collect()
}

#[test]
fn a_description_is_one_commit_that_changes_only_its_template_toml() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let before = repository.read(RUST);

    let commit = save_new(&repository, &read_at).unwrap();

    let (parents, message) = repository.commit_details(&commit);
    assert_eq!(parents, std::slice::from_ref(&read_at));
    assert_eq!(message, "Change the description of template rust");
    assert_eq!(changed_paths(&repository, &read_at, &commit), [RUST]);
    assert_eq!(description_at(&repository, &commit).as_deref(), Some(NEW));
    let old_value = "\"Rust project: the base workflow plus Rust conventions\"";
    let (head, tail) = before.split_once(old_value).unwrap();
    let after = repository.read(RUST);
    assert!(after.starts_with(head) && after.ends_with(tail), "{after}");
    assert!(!after.contains(old_value));
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

#[test]
fn a_save_read_at_an_older_commit_is_refused_and_writes_nothing() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    repository.write("local/fragments/later.md", "later");
    let current = repository.commit_all("someone else");

    let error = save_new(&repository, &read_at).unwrap_err();

    assert_eq!(
        error,
        WriteError::Stale {
            read_at,
            current: current.clone()
        }
    );
    assert!(error
        .to_string()
        .contains("the library changed since it was read"));
    assert_eq!(repository.head_id(), current);
    assert!(repository.status().is_empty());
}

#[test]
fn a_name_that_is_no_local_template_is_refused_and_writes_nothing() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    for name in [
        "missing",
        "rust/../game",
        "../local/templates/rust",
        "",
        "rust\u{202E}",
    ] {
        let error = repository
            .library()
            .store_description(name, &read_at, NEW)
            .unwrap_err();

        assert_eq!(error, WriteError::UnknownTemplate(name.to_string()));
        assert!(error.to_string().contains("no local template"));
    }
    assert_eq!(repository.commit_count(), 1);
    assert!(repository.status().is_empty());
}

#[test]
fn an_uncommitted_change_of_the_file_is_refused_and_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let edited = format!("{}# my note\n", repository.read(RUST));
    repository.write(RUST, &edited);

    let error = save_new(&repository, &read_at).unwrap_err();

    assert_eq!(error, WriteError::Unsaved(RUST.to_string()));
    assert_eq!(repository.read(RUST), edited);
    assert_eq!(repository.commit_count(), 1);
}

#[test]
fn a_staged_change_of_the_file_is_refused_even_when_the_disk_was_reverted() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let committed = repository.read(RUST);
    repository.write(RUST, &format!("{committed}# staged\n"));
    repository.stage(RUST);
    repository.write(RUST, &committed);

    let error = save_new(&repository, &read_at).unwrap_err();

    assert_eq!(error, WriteError::Unsaved(RUST.to_string()));
    assert_eq!(repository.commit_count(), 1);
}

#[test]
fn an_unchanged_description_makes_no_commit() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let same = description_at(&repository, &read_at).unwrap();

    let commit = repository
        .library()
        .store_description("rust", &read_at, &same)
        .unwrap();

    assert_eq!(commit, read_at);
    assert_eq!(repository.commit_count(), 1);
}

#[test]
fn a_bare_library_gets_the_commit_without_a_working_tree() {
    let source = TestRepository::from_fixtures();
    let bare = tempfile::TempDir::new().unwrap();
    let url = source.path().to_str().unwrap();
    git2::build::RepoBuilder::new()
        .bare(true)
        .clone(url, bare.path())
        .unwrap();
    let library = GitLibrary::open(bare.path()).unwrap();

    let commit = library
        .store_description("rust", &library.commit(), NEW)
        .unwrap();

    let reopened = GitLibrary::open_at(bare.path(), &commit).unwrap();
    assert_eq!(rust_description(&reopened).as_deref(), Some(NEW));
}

/// A committed symlink as `template.toml`, or as the template's folder, is no template, as the
/// listing shows: the save is refused as unknown, not as a failed write.
#[cfg(unix)]
#[test]
fn a_committed_symlink_as_template_toml_is_an_unknown_template() {
    let repository = TestRepository::from_fixtures();
    repository.symlink("local/templates/ln/template.toml", "../rust/template.toml");
    repository.symlink("local/templates/folder", "rust");
    let read_at = repository.commit_all("symlinked templates");
    let committed = repository.read(RUST);

    for name in ["ln", "folder"] {
        let error = repository
            .library()
            .store_description(name, &read_at, NEW)
            .unwrap_err();

        assert_eq!(error, WriteError::UnknownTemplate(name.to_string()));
    }
    assert_eq!(repository.head_id(), read_at);
    assert_eq!(repository.read(RUST), committed);
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

/// A symlink in place of the working-tree file is refused even when it shows the committed text,
/// so nothing is ever written through it.
#[cfg(unix)]
#[test]
fn a_symlink_in_place_of_the_file_is_refused_and_its_target_kept() {
    let repository = TestRepository::from_fixtures();
    let read_at = repository.head_id();
    let committed = repository.read(RUST);
    repository.write("elsewhere.toml", &committed);
    std::fs::remove_file(repository.path().join(RUST)).unwrap();
    repository.symlink(RUST, "../../../elsewhere.toml");

    let error = save_new(&repository, &read_at).unwrap_err();

    assert_eq!(error, WriteError::Unsaved(RUST.to_string()));
    assert_eq!(repository.read("elsewhere.toml"), committed);
    assert_eq!(repository.commit_count(), 1);
}
