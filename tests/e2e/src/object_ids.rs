//! Commit ids that read like a pin and name no single commit, in a library built to hold them:
//! the id of a tag object, which leads to a commit and is none, and digits an object shares with
//! a commit or with another commit (`lock_pins::pin_coding_to` writes one into a lock).
//!
//! Every abbreviation here has at least four digits and fits exactly the objects the helper
//! made it for: a longer one is taken where the head's first four are also another object's, so
//! no test fails for the clock's choice of an id. A search for n digits hashes about 16^n
//! candidates and stops at a bound; a head that would need more than five digits is refused.

use git2::{ObjectType, Oid};

use crate::library_repo::LibraryRepo;
use crate::release_tags::{release, ReleaseTag};

/// The fewest digits a commit id may be written with.
const FEWEST_DIGITS: usize = 4;

/// The most digits a helper hands out: about 16^5 hashes find an id sharing five.
const MOST_DIGITS: usize = 5;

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
    let wanted = Wanted {
        kind: ObjectType::Commit,
        digits: &digits,
    };
    store_sharing_digits(library, &wanted, unreachable_commit(library));
    digits
}

/// Stores a commit on no branch, which is not the head, and a blob whose id starts with the
/// commit's first four digits; returns those digits, which fit the two only and hold a letter,
/// and the commit's id. The ids are made from numbers alone, so they are the same on every run
/// unless the clock's head takes their digits.
pub fn commit_and_blob_sharing_digits(library: &LibraryRepo) -> (String, String) {
    let commit = unreachable_commit(library);
    let (id, digits) = store_first_unused(library, ObjectType::Commit, commit);
    store_sharing_digits(library, &Wanted::blob(&digits), blob("blob"));
    (digits, id)
}

/// Stores two blobs whose ids start with the same digits, which no other object of the library
/// starts with; returns those digits, which fit no commit.
pub fn blobs_sharing_digits_no_commit_has(library: &LibraryRepo) -> String {
    let (_, digits) = store_first_unused(library, ObjectType::Blob, blob("first"));
    store_sharing_digits(library, &Wanted::blob(&digits), blob("second"));
    digits
}

/// The first digits of the head, as many as it takes for no other object to start with them.
/// Panics when that is more than `MOST_DIGITS`: another object shares the head's first five,
/// about once in 16^5 runs per object of the library.
pub fn digits_only_the_head_has(library: &LibraryRepo) -> String {
    let head = library.head();
    let alone = |count: &usize| objects_starting(library, &head[..*count]) == 1;
    match (FEWEST_DIGITS..=MOST_DIGITS).find(alone) {
        Some(count) => head[..count].to_string(),
        None => panic!("another object starts with the first {MOST_DIGITS} digits of {head}"),
    }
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

/// Candidate commits of the head's tree, numbered, on no branch and signed at a fixed second.
fn unreachable_commit(library: &LibraryRepo) -> impl Fn(u32) -> Vec<u8> + '_ {
    let repository = library.repository();
    let tree = repository.head().and_then(|head| head.peel_to_tree());
    let (tree, who) = (tree.expect("a tree"), library.signature_at(100));
    move |number| {
        let message = format!("commit {number}");
        let made = repository.commit_create_buffer(&who, &who, &message, &tree, &[]);
        made.expect("a commit's text").to_vec()
    }
}

/// Stores the first candidate, as an object of `kind`, whose first four digits hold a letter (so
/// their upper case differs) and start no object of the library; returns its id and the digits.
fn store_first_unused(
    library: &LibraryRepo,
    kind: ObjectType,
    candidate: impl Fn(u32) -> Vec<u8>,
) -> (String, String) {
    let unused = |content: Vec<u8>| {
        let id = id_of(kind, &content);
        let digits = id[..FEWEST_DIGITS].to_string();
        let holds_letter = digits.bytes().any(|digit| digit.is_ascii_alphabetic());
        let usable = holds_letter && objects_starting(library, &digits) == 0;
        usable.then_some((content, id, digits))
    };
    let mut candidates = (0..bound(FEWEST_DIGITS)).map(candidate);
    let found = candidates.find_map(unused).expect("an id no object shares");
    let (content, id, digits) = found;
    write_object(library, kind, &content);
    (id, digits)
}

/// Stores the first candidate whose id, as an object of the kind wanted, starts with its
/// digits. Ids are hashed without storing, so only the one found is written.
fn store_sharing_digits(
    library: &LibraryRepo,
    wanted: &Wanted,
    candidate: impl Fn(u32) -> Vec<u8>,
) {
    let shares = |content: &Vec<u8>| id_of(wanted.kind, content).starts_with(wanted.digits);
    let mut candidates = (0..bound(wanted.digits.len())).map(candidate);
    let found = candidates.find(shares).expect("an id sharing the digits");
    write_object(library, wanted.kind, &found);
}

/// How many candidates a search for that many digits hashes at most: 16 times as many as it
/// expects to, so it runs out about once in e^16 searches.
fn bound(digits: usize) -> u32 {
    16_u32.pow(u32::try_from(digits).expect("a few digits") + 1)
}

fn id_of(kind: ObjectType, content: &[u8]) -> String {
    Oid::hash_object(kind, content).expect("an id").to_string()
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

fn write_object(library: &LibraryRepo, kind: ObjectType, content: &[u8]) {
    let objects = library.repository().odb().expect("the object store");
    objects.write(kind, content).expect("the object stored");
}
