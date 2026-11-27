//! A pin is a commit id; nothing that can move is accepted.

use ctxm_core::library::ReleaseStore;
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

// catches: a commit id whose object git cannot read answered as no commit, so the caller is
// told to restore a commit the library holds, and git's cause is lost.
#[test]
fn a_full_id_whose_object_cannot_be_read_is_an_error_with_gits_cause() {
    let repository = TestRepository::from_fixtures();
    let id = "1234567890123456789012345678901234567890";
    let folder = repository.path().join(".git/objects/12");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(&id[2..]), b"not a compressed object").unwrap();

    let opened = repository.library().open_commit(id).err();

    let message = opened.expect("an error, not a commit").to_string();
    assert!(message.contains("the library's objects"), "{message}");
    assert!(message.contains("inflate"), "{message}");
}
