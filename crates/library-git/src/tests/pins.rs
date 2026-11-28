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

// catches: an abbreviation of several commits pinned as a guess at one of them, or refused
// without the digits that were given.
#[test]
fn an_abbreviation_that_fits_several_commits_is_reported_as_ambiguous() {
    let repository = TestRepository::from_fixtures();
    let digits = repository.commit_sharing_digits(&repository.head_id());

    let error = GitLibrary::open_at(repository.path(), &digits)
        .err()
        .unwrap();

    assert!(matches!(error, OpenError::AmbiguousCommit { .. }));
    assert!(error.to_string().contains(&digits));
}

// catches: `open_at` counting objects of any kind, so a pin `open_commit` reads as its commit
// is refused as ambiguous where the library is opened at it (taking one template out).
#[test]
fn an_abbreviation_that_fits_one_commit_and_a_blob_pins_the_commit() {
    let repository = TestRepository::from_fixtures();
    let head = repository.head_id();
    let digits = repository.blob_sharing_digits(&head);

    let library = repository.library_at(&digits.to_ascii_uppercase());

    assert_eq!(library.commit(), head);
}

// catches: an abbreviation no commit has refused as ambiguous for the blobs it fits, where
// `open_commit` answers that no commit has it.
#[test]
fn an_abbreviation_that_fits_only_blobs_is_no_commit() {
    let repository = TestRepository::from_fixtures();
    let blob = repository.repository.blob(b"a blob").unwrap().to_string();
    let digits = repository.blob_sharing_digits(&blob);

    let error = GitLibrary::open_at(repository.path(), &digits)
        .err()
        .unwrap();

    assert!(matches!(error, OpenError::UnknownCommit { .. }), "{error}");
}

// catches: the id of an annotated tag followed to the commit it marks, so a pin holds an id
// that is no commit and `open_at` reads what `open_commit` refuses (REQ-010 A1.4).
#[test]
fn the_id_of_an_annotated_tag_is_no_commit_for_a_pin_or_for_the_port() {
    let repository = TestRepository::from_fixtures();
    let tag = repository.tag_head("rust@1.0", 100);

    let library = repository.library();

    for id in [tag.as_str(), &tag[..12]] {
        let error = GitLibrary::open_at(repository.path(), id).err();
        let opened = library.open_commit(id).expect("no error");

        let refused = error.expect("a refusal, not the tagged commit");
        assert!(
            matches!(refused, OpenError::UnknownCommit { .. }),
            "{refused}"
        );
        assert!(opened.is_none(), "{id} opened a commit");
    }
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
