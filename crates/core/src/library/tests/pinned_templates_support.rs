//! Test support for applying and drafting at a pin: a library with three commits. `coding`
//! writes `coding.txt` (`v1`, `v2`, `v3`), released at 2.0 (first commit) and 2.1-a (second); the
//! third commit is unreleased work. `nix` writes `nix.txt` and was released at 1.0 (first
//! commit); `lone` writes `lone.txt` and never was released.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use crate::library::Library;

pub struct PinnedTemplates {
    pub releases: MemoryLibrary,
    /// The library as it is now: the third commit.
    pub now: MemoryStore,
    pub commits: [String; 3],
}

fn at(coding: &str) -> MemoryStore {
    let mut store = MemoryStore::default();
    for (name, text) in [("coding", coding), ("nix", "nix"), ("lone", "lone")] {
        let template = format!("[[entry]]\nfragment = \"{name}.txt\"\ntarget = \"{name}.txt\"\n");
        store = store
            .with_template(name, &template)
            .with_fragment_bytes(&format!("{name}.txt"), text.as_bytes());
    }
    store
}

impl PinnedTemplates {
    pub fn new() -> Self {
        let first = MemoryLibrary::new(at("v1"))
            .with_release("coding", "2.0", 100)
            .with_release("nix", "1.0", 110);
        let first_id = first.commit();
        let second = first
            .with_commit(at("v2"))
            .with_release("coding", "2.1-a", 200);
        let second_id = second.commit();
        let third = second.with_commit(at("v3"));
        let commits = [first_id, second_id, third.commit()];
        Self {
            releases: third,
            now: at("v3"),
            commits,
        }
    }

    /// The library opened at the third commit.
    pub fn library(&self) -> Library<'_> {
        Library {
            store: &self.now,
            releases: &self.releases,
        }
    }

    /// The commit the library is opened at.
    pub fn opened(&self) -> &str {
        &self.commits[2]
    }
}
