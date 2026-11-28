//! Lock texts with a template pinned to a version (lock format 8, REQ-010 A1.4), made from the
//! text a project's lock holds, as a later ctxm or a hand edit leaves it, and sandboxes of a
//! project locked so against a library whose release of that version is there, moved or gone.
//! Nothing here checks the pin: the version may be one the grammar refuses, for the tests of
//! refusals. And commit ids that read like a pin and name no single commit: the id of a tag
//! object, and digits an object shares with a commit (`pin_coding_to` writes one into a lock).

use git2::{ObjectType, Oid};

use crate::apply_sandbox::ApplySandbox;
use crate::legacy_sandbox::locked_by_0_7;
use crate::library_repo::LibraryRepo;
use crate::release_tags::{move_release, release, ReleaseTag};
use crate::released_templates::commit_template;

const LOCK: &str = ".ctxm/ctxm.lock";

/// The format the pins below need.
const VERSION_PIN_FORMAT: &str = "version = 8\n";

/// `lock` with `template` pinned to `version` at the commit the lock records for it, in format 8.
/// Panics when `lock` lists no such template with `source = "local"`.
pub fn pinned_to_version(lock: &str, template: &str, version: &str) -> String {
    let table = format!("name = \"{template}\"\nsource = \"local\"\n");
    assert!(
        lock.contains(&table),
        "the lock lists no template {template}"
    );
    let pinned = format!("{table}version = \"{version}\"\n");
    in_version_pin_format(&lock.replacen(&table, &pinned, 1))
}

/// `lock` with its first line, the format version, made 8.
fn in_version_pin_format(lock: &str) -> String {
    let (_, rest) = lock.split_once('\n').expect("a format line");
    format!("{VERSION_PIN_FORMAT}{rest}")
}

/// A project locked by 0.7 whose lock pins `coding` to version `pinned`, while the library
/// released `released` at its head: the sandbox and that commit.
pub fn pinned_to_released(pinned: &str, released: &str) -> (ApplySandbox, String) {
    let sandbox = locked_by_0_7();
    let head = sandbox.library.head();
    let tag = ReleaseTag::on(&head, "coding", released).at(100);
    release(&sandbox.library, &tag);
    let lock = pinned_to_version(&sandbox.read(LOCK), "coding", pinned);
    sandbox.project_file(LOCK, lock.as_bytes());
    (sandbox, head)
}

/// A project pinned to `coding@1.0` at the library's head, and the tag then moved to a later
/// commit: the sandbox, the recorded commit and the later one.
pub fn pinned_to_a_moved_release() -> (ApplySandbox, String, String) {
    let (sandbox, pinned) = pinned_to_released("1.0", "1.0");
    let later = commit_template(&sandbox.library, "coding", "work after 1.0");
    let moved = ReleaseTag::on(&later, "coding", "1.0").at(200);
    move_release(&sandbox.library, &moved);
    (sandbox, pinned, later)
}

/// A project pinned to `coding@1.0` whose release is gone: the library holds only `coding@0.9`.
/// The sandbox and the recorded commit.
pub fn pinned_to_a_gone_release() -> (ApplySandbox, String) {
    pinned_to_released("1.0", "0.9")
}

/// The digits a shared abbreviation has: the fewest a pin may be written with.
const SHARED_DIGITS: usize = 4;

/// The sandbox's lock with the commit pin of `coding`, the library's head, written as `pin`;
/// the other templates keep theirs. Panics unless `coding` is pinned to the head.
pub fn pin_coding_to(sandbox: &ApplySandbox, pin: &str) {
    let table = "name = \"coding\"\nsource = \"local\"\ncommit = \"";
    let pinned = format!("{table}{}\"", sandbox.library.head());
    let lock = sandbox.read(LOCK);
    assert!(lock.contains(&pinned), "coding is not pinned to the head");
    let hostile = lock.replacen(&pinned, &format!("{table}{pin}\""), 1);
    sandbox.project_file(LOCK, hostile.as_bytes());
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

/// Stores a blob whose id starts with the first digits of the library's head; returns those
/// digits, which fit one commit and one blob.
pub fn blob_sharing_digits_with_head(library: &LibraryRepo) -> String {
    let blob = |number: u32| format!("blob {number}").into_bytes();
    store_sharing_digits_with_head(library, ObjectType::Blob, blob)
}

/// Stores a commit, on no branch, whose id starts with the first digits of the library's head;
/// returns those digits, which fit two commits.
pub fn commit_sharing_digits_with_head(library: &LibraryRepo) -> String {
    let repository = library.repository();
    let tree = repository.head().and_then(|head| head.peel_to_tree());
    let (tree, who) = (tree.expect("a tree"), library.signature_at(100));
    let commit = |number: u32| {
        let message = format!("commit {number}");
        let made = repository.commit_create_buffer(&who, &who, &message, &tree, &[]);
        made.expect("a commit's text").to_vec()
    };
    store_sharing_digits_with_head(library, ObjectType::Commit, commit)
}

/// Stores the first candidate whose id, as an object of `kind`, starts with the head's first
/// digits. Ids are hashed without storing, so only the one found is written.
fn store_sharing_digits_with_head(
    library: &LibraryRepo,
    kind: ObjectType,
    candidate: impl Fn(u32) -> Vec<u8>,
) -> String {
    let digits = library.head()[..SHARED_DIGITS].to_string();
    let shares = |content: &Vec<u8>| {
        let hashed = Oid::hash_object(kind, content).expect("an id");
        hashed.to_string().starts_with(&digits)
    };
    let mut candidates = (0..u32::MAX).map(candidate);
    let found = candidates.find(shares).expect("an id sharing the digits");
    let objects = library.repository().odb().expect("the object store");
    objects.write(kind, &found).expect("the object stored");
    digits
}
