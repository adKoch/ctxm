//! Taking a new `template.toml` text back out of the working tree and the index after a later
//! step failed: only what `apply_to_worktree` changed goes back, and what the user staged or
//! wrote since is kept.

use std::fs;
use std::path::Path;

use git2::Repository;

use super::ManifestChange;
use crate::tests::builder::TestRepository;

const PATH: &str = "local/templates/rust/template.toml";
const RELEASED: &[u8] = b"[template]\ndescription = \"released\"\n";
const THEIRS: &[u8] = b"[template]\ndescription = \"the user's\"\n";

fn change(repository: &Repository) -> ManifestChange<'_> {
    let parent = repository.head().unwrap().peel_to_commit().unwrap();
    ManifestChange::new(repository, parent, "rust").expect("the template")
}

/// The user's own text of the file, written and staged as `git add` does.
fn stage_theirs(library: &TestRepository, repository: &Repository) {
    fs::write(library.path().join(PATH), THEIRS).unwrap();
    let mut index = repository.index().unwrap();
    index.read(true).unwrap();
    index.add_path(Path::new(PATH)).unwrap();
    index.write().unwrap();
}

fn staged_blob(repository: &Repository) -> git2::Oid {
    let mut index = repository.index().unwrap();
    index.read(true).unwrap();
    index.get_path(Path::new(PATH), 0).expect("staged").id
}

// catches: an undo that stages the committed text again, or writes it to disk, over a change
// the user staged and wrote since the release's text was applied.
#[test]
fn an_undo_keeps_what_the_user_staged_and_wrote_since() {
    let library = TestRepository::from_fixtures();
    let repository = Repository::open(library.path()).unwrap();
    let change = change(&repository);
    let edited = change.edited(RELEASED).unwrap();
    change.apply_to_worktree(&edited).expect("applied");
    stage_theirs(&library, &repository);
    let theirs = repository.blob(THEIRS).unwrap();

    change.undo_worktree(&edited).expect("undone");

    assert_eq!(staged_blob(&repository), theirs);
    assert_eq!(fs::read(library.path().join(PATH)).unwrap(), THEIRS);
}

// catches: an undo after a release whose text did not change that rewrites the index entry,
// losing a `git add` of the file the user made in the meantime.
#[test]
fn an_undo_of_an_unchanged_text_touches_nothing() {
    let library = TestRepository::from_fixtures();
    let repository = Repository::open(library.path()).unwrap();
    let change = change(&repository);
    let committed = change.committed_text().as_bytes().to_vec();
    let edited = change.edited(&committed).unwrap();
    change.apply_to_worktree(&edited).expect("applied");
    stage_theirs(&library, &repository);
    let theirs = repository.blob(THEIRS).unwrap();

    change.undo_worktree(&edited).expect("undone");

    assert_eq!(staged_blob(&repository), theirs);
    assert_eq!(fs::read(library.path().join(PATH)).unwrap(), THEIRS);
}

// catches: an undo whose own failure is lost, so a caller reports the released text as taken
// back while it is still staged.
#[test]
fn an_undo_that_cannot_write_the_index_is_an_error() {
    let library = TestRepository::from_fixtures();
    let repository = Repository::open(library.path()).unwrap();
    let change = change(&repository);
    let edited = change.edited(RELEASED).unwrap();
    change.apply_to_worktree(&edited).expect("applied");
    fs::write(repository.path().join("index.lock"), "").unwrap();

    let undone = change.undo_worktree(&edited);

    assert!(undone.is_err());
    assert_eq!(staged_blob(&repository), edited.id);
}

// catches: the unchanged-text guard gone from applying or from the undo, so a release whose
// text equals the committed one stages it again and fails where the index cannot be written,
// or is answered as unfinished, naming a file it never changed.
#[test]
fn an_unchanged_text_is_applied_and_undone_without_writing_the_index() {
    let library = TestRepository::from_fixtures();
    let repository = Repository::open(library.path()).unwrap();
    let change = change(&repository);
    let committed = change.committed_text().as_bytes().to_vec();
    let edited = change.edited(&committed).unwrap();
    fs::write(repository.path().join("index.lock"), "").unwrap();

    let applied = change.apply_to_worktree(&edited);
    let undone = change.undo_worktree(&edited);

    assert_eq!((applied, undone), (Ok(()), Ok(())));
}
