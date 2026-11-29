//! Commit ids that read like a pin and name no single commit, in a library built to hold them:
//! the id of a tag object, which leads to a commit and is none, and digits an object shares with
//! a commit or with another commit (`lock_pins::pin_template_to` writes one into a lock).
//!
//! Every abbreviation here has at least four digits and fits exactly the objects the helper
//! made it for: a longer one is taken where the head's first four are also another object's.
//! The helpers that abbreviate the head take only a library whose commits are signed at a fixed
//! second (`LibraryRepo::signing_at_a_fixed_second`) and that holds no object the clock signed, so
//! its ids, and the digits, are the same on every run and no test fails for the clock's choice of an id.
//!
//! A search for n digits expects about 16^n hashes and stops at 16^(n+1): 16^5 for four digits,
//! 16^6 (about 16.8 million) for five, the most handed out. A search runs out about once in e^16.

use git2::{ObjectType, Oid};

use crate::library_repo::{LibraryRepo, FIXED_SECOND};
use crate::release_tags::{release, ReleaseTag};

/// The fewest digits a commit id may be written with.
const FEWEST_DIGITS: usize = 4;

/// The most digits a helper hands out: a search for five expects about 16^5 hashes.
const MOST_DIGITS: usize = 5;

/// An object a helper stored and the digits a test looks it up by.
pub struct Abbreviated {
    pub id: String,
    pub digits: String,
}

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
/// commit's first four digits, which fit the two only and hold a letter; returns the commit.
/// Both are numbered candidates, and the commit holds the head's tree: their ids are the same on
/// every run while the fixture's files are, unless a head the clock signed takes their digits.
pub fn commit_and_blob_sharing_digits(library: &LibraryRepo) -> Abbreviated {
    let commit = unreachable_commit(library);
    let stored = store_first_lettered_unused(library, ObjectType::Commit, commit);
    store_sharing_digits(library, &Wanted::blob(&stored.digits), blob("blob"));
    stored
}

/// Stores two blobs whose ids start with the same digits, which no other object of the library
/// starts with; returns those digits, which fit no commit.
pub fn blobs_sharing_digits_no_commit_has(library: &LibraryRepo) -> String {
    let first = store_first_lettered_unused(library, ObjectType::Blob, blob("first"));
    store_sharing_digits(library, &Wanted::blob(&first.digits), blob("second"));
    first.digits
}

/// The first digits of the head, as many as it takes for no other object to start with them.
/// Panics when an object of the library is signed after `FIXED_SECOND` (the clock signed it), and when another object shares the
/// head's first `MOST_DIGITS`: with fixed ids that fails on every run, never by chance.
pub fn digits_only_the_head_has(library: &LibraryRepo) -> String {
    assert_no_object_signed_by_the_clock(library);
    let head = library.head();
    let alone = |count: &usize| objects_starting(library, &head[..*count]) == 1;
    match (FEWEST_DIGITS..=MOST_DIGITS).find(alone) {
        Some(count) => head[..count].to_string(),
        None => panic!(
            "the fixture's fixed ids collide: another object starts with the first \
             {MOST_DIGITS} digits of the head {head}; change the fixture's files or messages"
        ),
    }
}

/// Every commit and tag object is signed at or before `FIXED_SECOND`: the fixture's commits at it,
/// the helpers' objects and tags earlier. One the clock signed is later, and its id would change
/// from run to run, with the digits made from it.
fn assert_no_object_signed_by_the_clock(library: &LibraryRepo) {
    let repository = library.repository();
    let objects = repository.odb().expect("the object store");
    objects
        .foreach(|id| {
            let object = repository.find_object(*id, None).expect("a stored object");
            let signed = signing_second(&object);
            assert!(
                signed.is_none_or(|second| second <= FIXED_SECOND),
                "object {id} is signed by the clock: build the fixture with \
                 `signing_at_a_fixed_second` and add nothing the clock signs"
            );
            true
        })
        .expect("every object read");
}

/// The second a commit or a tag object is signed at; none for any other object.
fn signing_second(object: &git2::Object<'_>) -> Option<i64> {
    match object.kind() {
        Some(ObjectType::Commit) => object.as_commit().map(|c| c.committer().when().seconds()),
        Some(ObjectType::Tag) => object.as_tag()?.tagger().map(|t| t.when().seconds()),
        _ => None,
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

/// Stores the first candidate, as an object of `kind`, whose first four digits hold a letter and
/// start no object of the library; returns it with those digits. The letter is for a test that
/// gives the digits in upper case; a test that does not is served by them as well.
fn store_first_lettered_unused(
    library: &LibraryRepo,
    kind: ObjectType,
    candidate: impl Fn(u32) -> Vec<u8>,
) -> Abbreviated {
    let unused = |content: Vec<u8>| {
        let id = id_of(kind, &content);
        let digits = id[..FEWEST_DIGITS].to_string();
        let holds_letter = digits.bytes().any(|digit| digit.is_ascii_alphabetic());
        let usable = holds_letter && objects_starting(library, &digits) == 0;
        usable.then_some((content, Abbreviated { id, digits }))
    };
    let mut candidates = (0..bound(FEWEST_DIGITS)).map(candidate);
    let (content, stored) = candidates.find_map(unused).expect("an id no object shares");
    write_object(library, kind, &content);
    stored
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
