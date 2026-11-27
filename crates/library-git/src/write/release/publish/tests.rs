//! The references a release moves, against the races its checks cannot see: a tag of its name,
//! or a commit on the branch, made by another process after the checks and before the
//! references move.

use ctxm_core::library::{NewRelease, ReleaseError, TemplateName, Version, WriteError};
use git2::{Oid, Repository, Signature};

use super::{publish, Publication};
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
    parent: Oid,
    commit: Oid,
    annotation: Oid,
}

impl Prepared {
    fn new() -> Self {
        let library = TestRepository::from_fixtures();
        let repository = Repository::open(library.path()).expect("the library");
        let (parent, commit, annotation) = release_objects(&repository);
        Self {
            _library: library,
            repository,
            release: rust_at_1_0(parent),
            parent,
            commit,
            annotation,
        }
    }

    fn publish(&self) -> Result<(), ReleaseError> {
        let publication = Publication {
            release: &self.release,
            tag: TAG,
            message: MESSAGE,
            annotation: self.annotation,
            parent: self.parent,
            commit: self.commit,
        };
        publish(&self.repository, &publication)
    }

    fn branch_tip(&self) -> Oid {
        self.repository.head().unwrap().target().unwrap()
    }

    fn tag_target(&self) -> Option<Oid> {
        let tag = self.repository.find_reference(TAG_REFERENCE).ok()?;
        tag.target()
    }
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

/// What the core would plan; only the template and the version are read here.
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

    let refused = prepared.publish().unwrap_err();

    let expected = ReleaseError::AlreadyReleased {
        template: "rust".to_string(),
        version: Version::parse("1.0").unwrap(),
    };
    assert_eq!(refused, expected);
    assert_eq!(prepared.tag_target(), Some(theirs));
    assert_eq!(prepared.branch_tip(), prepared.parent);
}

// catches: a commit made on the branch after the checks lost because the branch was moved over
// it, or the release's tag left on a commit no branch holds.
#[test]
fn a_commit_made_since_the_checks_fails_the_release_and_takes_its_tag_away() {
    let prepared = Prepared::new();
    let signature = Signature::now("test", "test@example.com").unwrap();
    let parent = prepared.repository.find_commit(prepared.parent).unwrap();
    let tree = parent.tree().unwrap();
    let theirs = prepared
        .repository
        .commit(
            Some("HEAD"),
            &signature,
            &signature,
            "theirs",
            &tree,
            &[&parent],
        )
        .unwrap();

    let failed = prepared.publish().unwrap_err();

    assert!(
        matches!(failed, ReleaseError::Write(WriteError::Failed(_))),
        "{failed}"
    );
    assert_eq!(prepared.tag_target(), None);
    assert_eq!(prepared.branch_tip(), theirs);
}
