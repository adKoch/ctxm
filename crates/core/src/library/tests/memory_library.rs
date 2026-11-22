//! Test support: an in-memory library with a past. It holds commits and releases and answers
//! as the versions port's contract says, so a core test sees what a real library would give.

use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{LibraryStore, Release, ReleaseStore, ReleaseTime, StoreError};

/// A commit id no `MemoryLibrary` holds.
const LOST_COMMIT: &str = "ffffffffffffffffffffffffffffffffffffffff";

pub struct MemoryLibrary {
    history: History,
}

/// The commits and the releases: everything a write to the library could change.
#[derive(Debug, Clone, PartialEq)]
pub struct History {
    /// Oldest first and never empty; the last is the library as it is now.
    commits: Vec<MemoryStore>,
    /// Each release with the name of its template.
    releases: Vec<(String, Release)>,
}

impl MemoryLibrary {
    /// A library whose first commit holds `content`.
    pub fn new(content: MemoryStore) -> Self {
        let history = History {
            commits: vec![content],
            releases: Vec::new(),
        };
        Self { history }
    }

    /// The library moves on: a new commit holding `content`.
    pub fn with_commit(mut self, content: MemoryStore) -> Self {
        self.history.commits.push(content);
        self
    }

    /// Releases the template at the commit the library is at, at that second.
    pub fn with_release(mut self, template: &str, version_text: &str, second: i64) -> Self {
        let release = released(version_text, second, self.commit());
        self.history.releases.push((template.to_string(), release));
        self
    }

    /// A release whose commit the library does not hold.
    pub fn with_lost_release(mut self, template: &str, version_text: &str) -> Self {
        let release = released(version_text, 0, LOST_COMMIT.to_string());
        self.history.releases.push((template.to_string(), release));
        self
    }

    /// The id of the commit the library is at, as a project or a plan records it.
    pub fn commit(&self) -> String {
        commit_id(self.history.commits.len() - 1)
    }
}

fn released(version_text: &str, second: i64, commit: String) -> Release {
    Release {
        version: version(version_text),
        commit,
        released_at: ReleaseTime::from_unix_seconds(second),
    }
}

/// Full ids, as a real library gives them: 40 hex digits, the first commit `…01`.
fn commit_id(position: usize) -> String {
    format!("{:040x}", position + 1)
}

impl ReleaseStore for MemoryLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let of_template = |(name, _): &&(String, Release)| name == template;
        let releases = self.history.releases.iter().filter(of_template);
        Ok(releases.map(|(_, release)| release.clone()).collect())
    }

    /// Only a full commit id finds a commit: a release's name or any other text finds none.
    fn open_commit(&self, commit: &str) -> Result<Option<Box<dyn LibraryStore + '_>>, StoreError> {
        let mut commits = self.history.commits.iter().enumerate();
        let found = commits.find(|(position, _)| commit_id(*position) == commit);
        Ok(found.map(|(_, content)| Box::new(content.clone()) as Box<dyn LibraryStore>))
    }
}
