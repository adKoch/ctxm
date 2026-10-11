//! A pin is a commit id; nothing that can move is accepted.

use tempfile::TempDir;

use crate::{GitLibrary, OpenError};

use super::builder::TestRepository;

#[test]
fn a_branch_named_like_a_short_id_does_not_shadow_the_commit() {
    let repository = TestRepository::from_fixtures();
    let pinned = repository.library().commit();
    repository.write("local/fragments/later.md", "x");
    let later = repository.commit_all("later");
    repository.branch(&pinned[..7], &later);

    let library = repository.library_at(&pinned[..7]);

    assert_eq!(library.commit(), pinned);
}

#[test]
fn revision_expressions_and_branch_names_are_not_commit_ids() {
    let repository = TestRepository::from_fixtures();
    repository.write("local/fragments/later.md", "x");
    repository.commit_all("later");

    for text in [
        "HEAD", "HEAD~1", "@{0}", ":/later", "master", "main", "abc", "",
    ] {
        let error = GitLibrary::open_at(repository.path(), text).err().unwrap();
        assert!(matches!(error, OpenError::NotACommitId { .. }), "{text}");
    }
}

#[test]
fn an_ambiguous_short_id_is_reported_as_ambiguous() {
    let repository = TestRepository::from_fixtures();
    let prefix = repository.ambiguous_prefix();

    let error = GitLibrary::open_at(repository.path(), &prefix)
        .err()
        .unwrap();

    assert!(matches!(error, OpenError::AmbiguousCommit { .. }));
    assert!(error.to_string().contains(&prefix));
}

#[test]
fn errors_print_paths_escaped() {
    let hostile = TempDir::new().unwrap().path().join("a\nb\x1b[31mc");

    let message = GitLibrary::open(&hostile).err().unwrap().to_string();

    assert!(!message.contains('\n') && !message.contains('\x1b'));
}
