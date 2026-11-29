//! Commit ids that read like a pin and name no single commit, in a library built to hold them:
//! the id of a tag object, which leads to a commit and is none, and digits an object shares with
//! a commit or with another commit (`lock_pins::pin_coding_to` writes one into a lock).
//!
//! Every abbreviation here has at least four digits and fits exactly the objects the helper
//! made it for: a longer one is taken where the head's first four are also another object's, so
//! no test fails for the clock's choice of an id.

use git2::{ObjectType, Oid};

use crate::library_repo::LibraryRepo;
use crate::release_tags::{release, ReleaseTag};

/// The fewest digits a commit id may be written with.
const FEWEST_DIGITS: usize = 4;

/// Releases `coding@1.0` at the library's head with an annotated tag and returns the id of the
/// tag object: an id the library holds that is no commit, though it leads to one.
pub fn tag_object_on_head(library: &LibraryRepo) -> String {
    let head = library.head();
    release(library, &ReleaseTag::on(&head, "coding", "1.0").at(100));
    let tag = library.repository().find_reference("refs/tags/coding@1.0");
    let object = tag.expect("the tag").target().expect("a tag object's id");
    assert_ne!(object.to_string(), head, "the tag is not annotated");
    object.to_string()
}

/// Stores a blob whose id starts with the digits only the library's head has; returns those
/// digits, which fit one commit and one blob.
pub fn blob_sharing_digits_with_head(library: &LibraryRepo) -> String {
    let digits = digits_only_the_head_has(library);
    store_sharing_digits(library, &Wanted::blob(&digits), blob("blob"));
    digits
}

/// Stores a commit, on no branch, whose id starts with the digits only the library's head has;
/// returns those digits, which fit two commits.
pub fn commit_sharing_digits_with_head(library: &LibraryRepo) -> String {
    let digits = digits_only_the_head_has(library);
    let repository = library.repository();
    let tree = repository.head().and_then(|head| head.peel_to_tree());
    let (tree, who) = (tree.expect("a tree"), library.signature_at(100));
    let commit = |number: u32| {
        let message = format!("commit {number}");
        let made = repository.commit_create_buffer(&who, &who, &message, &tree, &[]);
        made.expect("a commit's text").to_vec()
    };
    let wanted = Wanted {
        kind: ObjectType::Commit,
        digits: &digits,
    };
    store_sharing_digits(library, &wanted, commit);
    digits
}

/// Stores two blobs whose ids start with the same digits, which no other object of the library
/// starts with; returns those digits, which fit no commit.
pub fn blobs_sharing_digits_no_commit_has(library: &LibraryRepo) -> String {
    let mut candidates = (0..u32::MAX).map(blob("first"));
    let unused =
        |content: Vec<u8>| unused_digits(library, &content).map(|digits| (content, digits));
    let (found, digits) = candidates.find_map(unused).expect("an id no object shares");
    write_object(library, ObjectType::Blob, &found);
    store_sharing_digits(library, &Wanted::blob(&digits), blob("second"));
    digits
}

/// The digits an object of `kind` is looked for by, and the kind.
struct Wanted<'a> {
    kind: ObjectType,
    digits: &'a str,
}

impl<'a> Wanted<'a> {
    fn blob(digits: &'a str) -> Self {
        Self {
            kind: ObjectType::Blob,
            digits,
        }
    }
}

/// Candidate blobs, numbered, whose text starts with `kind`.
fn blob(kind: &'static str) -> impl Fn(u32) -> Vec<u8> {
    move |number| format!("{kind} {number}").into_bytes()
}

/// The first digits of the head, as many as it takes for no other object to start with them.
fn digits_only_the_head_has(library: &LibraryRepo) -> String {
    let head = library.head();
    let alone = |digits: &&str| objects_starting(library, digits) == 1;
    let prefixes = (FEWEST_DIGITS..=head.len()).map(|count| &head[..count]);
    prefixes
        .into_iter()
        .find(alone)
        .expect("the head alone")
        .into()
}

/// The first digits of the blob's id when no object of the library starts with them.
fn unused_digits(library: &LibraryRepo, content: &[u8]) -> Option<String> {
    let id = Oid::hash_object(ObjectType::Blob, content).expect("an id");
    let digits = id.to_string()[..FEWEST_DIGITS].to_string();
    (objects_starting(library, &digits) == 0).then_some(digits)
}

fn objects_starting(library: &LibraryRepo, digits: &str) -> usize {
    let objects = library.repository().odb().expect("the object store");
    let mut count = 0;
    let counted = objects.foreach(|id| {
        count += usize::from(id.to_string().starts_with(digits));
        true
    });
    counted.expect("every id read");
    count
}

/// Stores the first candidate whose id, as an object of the kind wanted, starts with its
/// digits. Ids are hashed without storing, so only the one found is written.
fn store_sharing_digits(
    library: &LibraryRepo,
    wanted: &Wanted,
    candidate: impl Fn(u32) -> Vec<u8>,
) {
    let shares = |content: &Vec<u8>| {
        let hashed = Oid::hash_object(wanted.kind, content).expect("an id");
        hashed.to_string().starts_with(wanted.digits)
    };
    let mut candidates = (0..u32::MAX).map(candidate);
    let found = candidates.find(shares).expect("an id sharing the digits");
    write_object(library, wanted.kind, &found);
}

fn write_object(library: &LibraryRepo, kind: ObjectType, content: &[u8]) {
    let objects = library.repository().odb().expect("the object store");
    objects.write(kind, content).expect("the object stored");
}
