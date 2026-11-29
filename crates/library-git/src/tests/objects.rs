//! Test support: what a hand or another tool leaves in a library repository beside ctxm's own
//! writes: a tag, and objects whose ids start with the same digits.
//!
//! Every abbreviation here has at least four digits and fits exactly the objects the helper made
//! it for: a longer one is taken where the first four are also another object's. The helpers
//! take only a repository whose head is signed at a fixed second (`builder::FIXED_SECOND`, as
//! `commit_all` signs), so its ids, and the digits, are the same on every run and no test fails
//! for the clock's choice of an id.

use git2::{ObjectType, Oid};

use super::builder::{signed_at, TestRepository, FIXED_SECOND};

/// The fewest digits a commit id may be written with.
const FEWEST_DIGITS: usize = 4;

/// The most digits a helper hands out: a search for five expects about 16^5 hashes.
pub(super) const MOST_DIGITS: usize = 5;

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

    /// Stores the first candidate whose id, as an object of `kind`, starts with the digits only
    /// `id` has. Ids are hashed without storing, so only the one found is written.
    fn store_sharing_digits(
        &self,
        id: &str,
        kind: ObjectType,
        candidate: impl Fn(u32) -> Vec<u8>,
    ) -> String {
        let digits = self.digits_only_it_has(id);
        let shares = |content: &Vec<u8>| {
            let hashed = Oid::hash_object(kind, content).expect("an id");
            hashed.to_string().starts_with(&digits)
        };
        let mut candidates = (0..u32::MAX).map(candidate);
        let found = candidates.find(shares).expect("an id sharing the digits");
        let objects = self.repository.odb().expect("the object store");
        objects.write(kind, &found).expect("the object stored");
        digits
    }

    /// The first digits of the object `id`, as many as it takes for no other object to start
    /// with them. Panics unless the head is signed at `FIXED_SECOND`, and when another object
    /// shares the first `MOST_DIGITS`: with fixed ids that fails on every run, never by chance.
    pub fn digits_only_it_has(&self, id: &str) -> String {
        self.assert_head_signed_at_fixed_second();
        let alone = |count: &usize| self.objects_starting(&id[..*count]) == 1;
        match (FEWEST_DIGITS..=MOST_DIGITS).find(alone) {
            Some(count) => id[..count].to_string(),
            None => panic!(
                "the fixture's fixed ids collide: another object starts with the first \
                 {MOST_DIGITS} digits of {id}; change the fixture's files or messages"
            ),
        }
    }

    fn assert_head_signed_at_fixed_second(&self) {
        let head = self.head_commit().expect("a head commit");
        assert_eq!(
            head.committer().when().seconds(),
            FIXED_SECOND,
            "the head is signed by the clock: commit it with `commit_all`"
        );
    }

    /// How many objects of any kind the repository holds whose ids start with `digits`.
    fn objects_starting(&self, digits: &str) -> usize {
        let objects = self.repository.odb().expect("the object store");
        let mut count = 0;
        let counted = objects.foreach(|id| {
            count += usize::from(id.to_string().starts_with(digits));
            true
        });
        counted.expect("every id read");
        count
    }
}
