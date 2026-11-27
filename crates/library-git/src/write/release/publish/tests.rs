//! The references a release moves, against the races its checks cannot see: a tag of its name,
//! a commit on the branch, or another branch checked out, made by another process after the
//! checks and before the references move; and a tag that cannot be taken away again.

use std::fs;

use ctxm_core::library::{NewRelease, ReleaseError, TemplateName, Version, WriteError};
use git2::{Oid, Repository, Signature};

use super::{create_tag, move_branch_or_take_away, publish, Publication, Stopped};
use crate::tests::builder::TestRepository;

const TAG: &str = "rust@1.0";
const TAG_REFERENCE: &str = "refs/tags/rust@1.0";
const MESSAGE: &str = "Release rust@1.0";

/// A library with one commit, and the release's commit and tag object built on it, which no
/// reference names yet: what `Releasing::run` holds when it publishes.
struct Prepared {
    _library: TestRepository,
    repository: Repository,
    release: NewRelease,
    branch: String,
    parent: Oid,
    commit: Oid,
    annotation: Oid,
}

impl Prepared {
    fn new() -> Self {
        let library = TestRepository::from_fixtures();
        let repository = Repository::open(library.path()).expect("the library");
        let branch = checked_out(&repository);
        let (parent, commit, annotation) = release_objects(&repository);
        Self {
            _library: library,
            repository,
            release: rust_at_1_0(parent),
            branch,
            parent,
            commit,
            annotation,
        }
    }

    fn publication(&self) -> Publication<'_> {
        Publication {
            release: &self.release,
            branch: &self.branch,
            tag: TAG,
            message: MESSAGE,
            annotation: self.annotation,
            parent: self.parent,
            commit: self.commit,
        }
    }

    fn publish(&self) -> Result<(), Stopped> {
        publish(&self.repository, &self.publication())
    }

    fn tip_of(&self, branch: &str) -> Oid {
        self.repository.refname_to_id(branch).expect("the branch")
    }

    fn tag_target(&self) -> Option<Oid> {
        let tag = self.repository.find_reference(TAG_REFERENCE).ok()?;
        tag.target()
    }

    /// A commit of another process on the checked-out branch, on top of the parent.
    fn commit_theirs(&self) -> Oid {
        let signature = Signature::now("test", "test@example.com").unwrap();
        let parent = self.repository.find_commit(self.parent).unwrap();
        let tree = parent.tree().unwrap();
        let made = self.repository.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "theirs",
            &tree,
            &[&parent],
        );
        made.unwrap()
    }
}

fn checked_out(repository: &Repository) -> String {
    let head = repository.head().expect("a branch");
    head.name().expect("a UTF-8 name").to_string()
}

/// The tip, and the release's commit on it with its tag object, as `Releasing::run` writes them.
fn release_objects(repository: &Repository) -> (Oid, Oid, Oid) {
    let parent = repository.head().unwrap().peel_to_commit().unwrap();
    let signature = Signature::now("test", "test@example.com").unwrap();
    let tree = parent.tree().unwrap();
    let commit = repository
        .commit(None, &signature, &signature, MESSAGE, &tree, &[&parent])
        .unwrap();
    let target = repository.find_object(commit, None).unwrap();
    let annotation = repository
        .tag_annotation_create(TAG, &target, &signature, MESSAGE)
        .unwrap();
    (parent.id(), commit, annotation)
}

/// What the core would plan; only the template, the version and `read_at` are read here.
fn rust_at_1_0(read_at: Oid) -> NewRelease {
    NewRelease {
        template: TemplateName::parse("rust").unwrap(),
        version: Version::parse("1.0").unwrap(),
        manifest: String::new(),
        read_at: read_at.to_string(),
    }
}

// catches: a tag of the release's name made after the checks replaced by the release, or the
// branch moved to a commit whose version someone else released.
#[test]
fn a_tag_made_since_the_checks_is_already_released_and_stays_where_it_was() {
    let prepared = Prepared::new();
    let theirs = prepared.parent;
    let made = prepared
        .repository
        .reference(TAG_REFERENCE, theirs, false, "theirs");
    made.unwrap();

    let stopped = prepared.publish().unwrap_err();

    let expected = ReleaseError::AlreadyReleased {
        template: "rust".to_string(),
        version: Version::parse("1.0").unwrap(),
    };
    assert_eq!(*stopped.cause, expected);
    assert!(!stopped.tag_left);
    assert_eq!(prepared.tag_target(), Some(theirs));
    assert_eq!(prepared.tip_of(&prepared.branch), prepared.parent);
}

// catches: a commit made on the branch after the checks lost because the branch was moved over
// it, the release's tag left on a commit no branch holds, or the race answered as a failure to
// write instead of a library changed since it was read.
#[test]
fn a_commit_made_since_the_checks_is_stale_and_takes_the_releases_tag_away() {
    let prepared = Prepared::new();
    let theirs = prepared.commit_theirs();

    let stopped = prepared.publish().unwrap_err();

    let expected = WriteError::Stale {
        read_at: prepared.parent.to_string(),
        current: theirs.to_string(),
    };
    assert_eq!(*stopped.cause, ReleaseError::Write(expected));
    assert!(!stopped.tag_left);
    assert_eq!(prepared.tag_target(), None);
    assert_eq!(prepared.tip_of(&prepared.branch), theirs);
}

// catches: the branch to move read again after the checks, so a release lands on whichever
// branch `HEAD` names by then, here another branch with the same tip.
#[test]
fn another_branch_checked_out_since_the_checks_is_not_the_one_that_moves() {
    let prepared = Prepared::new();
    let parent = prepared.repository.find_commit(prepared.parent).unwrap();
    prepared.repository.branch("other", &parent, false).unwrap();
    prepared.repository.set_head("refs/heads/other").unwrap();

    prepared.publish().expect("published");

    assert_eq!(prepared.tip_of(&prepared.branch), prepared.commit);
    assert_eq!(prepared.tip_of("refs/heads/other"), prepared.parent);
    assert_eq!(prepared.tag_target(), Some(prepared.annotation));
}

// catches: a tag that cannot be taken away after the branch failed reported as if nothing was
// written, so the version can never be released again and nobody is told which tag to delete.
#[test]
fn a_tag_that_cannot_be_taken_away_is_reported_as_left() {
    let prepared = Prepared::new();
    let publication = prepared.publication();
    let tag = create_tag(&prepared.repository, &publication).expect("the tag");
    let theirs = prepared.commit_theirs();
    let lock = prepared
        .repository
        .path()
        .join(format!("{TAG_REFERENCE}.lock"));
    fs::write(&lock, "").expect("the tag's lock held");

    let stopped = move_branch_or_take_away(&prepared.repository, &publication, tag).unwrap_err();

    assert!(stopped.tag_left, "{stopped:?}");
    assert!(matches!(
        *stopped.cause,
        ReleaseError::Write(WriteError::Stale { .. })
    ));
    assert_eq!(prepared.tag_target(), Some(prepared.annotation));
    assert_eq!(prepared.tip_of(&prepared.branch), theirs);
}
