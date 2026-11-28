//! The versions port's contract cases on the in-memory library: the same cases the git adapter
//! runs (`crates/library-git/src/tests/release_store_contract.rs`), so the double answers as a
//! real library does. This module is the double's side of them: it names the port, builds each
//! state the cases ask for, and includes the case files.

use super::memory_library::{History, MemoryLibrary, SHARED_PREFIX};
use super::memory_store::MemoryStore;
use crate::library as port;

#[path = "../../../tests/contract/release_store/mod.rs"]
mod cases;

/// The double as the cases build it.
struct Side(MemoryLibrary);

fn holding_coding(text: &str) -> MemoryStore {
    MemoryStore::default().with_template("coding", text)
}

impl cases::ContractSide for Side {
    type Store = MemoryLibrary;
    type Kept = History;

    fn holding_coding(text: &str) -> Self {
        Self(MemoryLibrary::new(holding_coding(text)))
    }

    fn with_commit(self, coding: &str) -> Self {
        Self(self.0.with_commit(holding_coding(coding)))
    }

    fn with_release(self, template: &str, version: &str, second: i64) -> Self {
        Self(self.0.with_release(template, version, second))
    }

    /// Every commit id of the double starts with `SHARED_PREFIX`, so a second commit is enough.
    fn with_commits_sharing_digits(self) -> (Self, String) {
        let another = self.with_commit("# another commit\n");
        (another, SHARED_PREFIX.to_string())
    }

    fn store(&self) -> &MemoryLibrary {
        &self.0
    }

    fn commit(&self) -> String {
        self.0.commit()
    }

    fn kept(&self) -> History {
        self.0.history()
    }
}
