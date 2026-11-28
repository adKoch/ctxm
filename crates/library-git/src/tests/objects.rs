//! Test support: what a hand or another tool leaves in a library repository beside ctxm's own
//! writes: a tag, and objects whose ids start with the same digits.

use git2::{ObjectType, Oid, Signature, Time};

use super::builder::TestRepository;

/// The digits a shared abbreviation has here: the fewest a commit id may be written with.
const DIGITS: usize = 4;

impl TestRepository {
    /// Tags the commit the repository is at with an annotated tag of this name, made at that
    /// second: a release, when the name is one. Returns the id of the tag object.
    pub fn tag_head(&self, name: &str, second: i64) -> String {
        let head = self.head_commit().expect("a commit to tag");
        let tagger = signed_at(second);
        let tagged = self
            .repository
            .tag(name, head.as_object(), &tagger, name, false);
        tagged.expect("the tag").to_string()
    }

    /// Stores a blob whose id starts with the first digits of `id`; returns those digits.
    pub fn blob_sharing_digits(&self, id: &str) -> String {
        let blob = |number: u32| format!("blob {number}").into_bytes();
        self.store_sharing_digits(id, ObjectType::Blob, blob)
    }

    /// Stores a commit, on no branch, whose id starts with the first digits of `id`; returns
    /// those digits.
    pub fn commit_sharing_digits(&self, id: &str) -> String {
        let tree = self.head_commit().expect("a commit").tree().expect("tree");
        let who = signed_at(100);
        let commit = |number: u32| {
            let message = format!("commit {number}");
            let made = self
                .repository
                .commit_create_buffer(&who, &who, &message, &tree, &[]);
            made.expect("a commit's text").to_vec()
        };
        self.store_sharing_digits(id, ObjectType::Commit, commit)
    }

    /// Stores the first candidate whose id, as an object of `kind`, starts with the first
    /// digits of `id`. Ids are hashed without storing, so only the one found is written.
    fn store_sharing_digits(
        &self,
        id: &str,
        kind: ObjectType,
        candidate: impl Fn(u32) -> Vec<u8>,
    ) -> String {
        let digits = &id[..DIGITS];
        let shares = |content: &Vec<u8>| {
            let hashed = Oid::hash_object(kind, content).expect("an id");
            hashed.to_string().starts_with(digits)
        };
        let mut candidates = (0..u32::MAX).map(candidate);
        let found = candidates.find(shares).expect("an id sharing the digits");
        let objects = self.repository.odb().expect("the object store");
        objects.write(kind, &found).expect("the object stored");
        digits.to_string()
    }
}

fn signed_at(second: i64) -> Signature<'static> {
    Signature::new("test", "test@example.com", &Time::new(second, 0)).expect("signature")
}
