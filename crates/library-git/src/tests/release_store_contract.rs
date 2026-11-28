//! The versions port's contract cases on the git adapter: the same cases the core runs on its
//! in-memory double (`crates/core/src/library/tests/release_store_contract.rs`). This module is
//! the adapter's side of them: it names the port, builds each state the cases ask for in a
//! throwaway repository, and includes the case files.

use ctxm_core::library as port;

use super::builder::TestRepository;
use crate::GitLibrary;

#[path = "../../../core/tests/contract/release_store/mod.rs"]
mod cases;

const CODING: &str = "local/templates/coding/template.toml";

/// A repository and the adapter opened on it, as the cases build them.
struct Side {
    repository: TestRepository,
    opened: GitLibrary,
}

/// What a release could change in a repository: its references, where `HEAD` is, what the
/// working tree and the index hold beyond the commit, and the template's file.
#[derive(Debug, PartialEq)]
struct Kept {
    references: Vec<(String, String)>,
    status: Vec<String>,
    coding: String,
}

impl Side {
    /// The adapter opened where the repository is now.
    fn opened_on(repository: TestRepository) -> Self {
        let opened = repository.library();
        Self { repository, opened }
    }
}

impl cases::ContractSide for Side {
    type Store = GitLibrary;
    type Kept = Kept;

    fn holding_coding(text: &str) -> Self {
        let repository = TestRepository::empty();
        repository.write(CODING, text);
        repository.commit_all("coding");
        Self::opened_on(repository)
    }

    fn with_commit(self, coding: &str) -> Self {
        self.repository.write(CODING, coding);
        self.repository.commit_all("coding edited");
        Self::opened_on(self.repository)
    }

    /// A tag made by hand; the adapter reads the repository's tags whatever it is pinned to.
    fn with_release(self, template: &str, version: &str, second: i64) -> Self {
        self.repository
            .tag_head(&format!("{template}@{version}"), second);
        self
    }

    /// A commit on no branch whose id starts as the id of the commit the repository is at.
    fn with_commits_sharing_digits(self) -> (Self, String) {
        let head = self.repository.head_id();
        let digits = self.repository.commit_sharing_digits(&head);
        (self, digits)
    }

    fn store(&self) -> &GitLibrary {
        &self.opened
    }

    fn commit(&self) -> String {
        self.repository.head_id()
    }

    fn kept(&self) -> Kept {
        Kept {
            references: self.repository.references(),
            status: self.repository.status(),
            coding: self.repository.read(CODING),
        }
    }
}
