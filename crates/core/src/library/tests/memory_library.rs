//! Test support: an in-memory library with a past. It holds commits and releases and answers
//! as the versions port's contract says, so a core test sees what a real library would give.
//! Its write side, `ReleaseWriter`, is `memory_library/storing.rs`.

mod storing;

use std::cell::RefCell;

use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::history::is_commit_id;
use crate::library::{
    AllReleases, LibraryAtCommit, NameRefusal, OpenCommitError, Release, ReleaseError,
    ReleaseStore, ReleaseTime, StoreError, Version,
};

/// The first digits every commit id of a `MemoryLibrary` shares, so that an abbreviation of
/// them fits every commit, as a short prefix can in a real library.
pub const SHARED_PREFIX: &str = "c0de";

pub struct MemoryLibrary {
    history: RefCell<History>,
    /// What the next `store_release` answers instead of keeping what it stored.
    failure: RefCell<Option<ReleaseError>>,
    /// Templates whose releases the library cannot name, each with the reason it gives.
    unusable_names: Vec<(String, NameRefusal)>,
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
        Self {
            history: RefCell::new(history),
            failure: RefCell::new(None),
            unusable_names: Vec::new(),
        }
    }

    /// The library moves on: a new commit holding `content`.
    pub fn with_commit(mut self, content: MemoryStore) -> Self {
        self.history.get_mut().commits.push(content);
        self
    }

    /// Releases the template at the commit the library is at, at that second.
    pub fn with_release(mut self, template: &str, version_text: &str, second: i64) -> Self {
        let release = released(version(version_text), second, self.commit());
        self.history.get_mut().mark(template, release);
        self
    }

    /// A release whose commit the library does not hold: no id of its starts `SHARED_PREFIX`.
    pub fn with_lost_release(mut self, template: &str, version_text: &str) -> Self {
        let release = released(version(version_text), 0, "f".repeat(40));
        self.history.get_mut().mark(template, release);
        self
    }

    /// Makes the next `store_release` fail with `error` once it has made its commit and marked
    /// the release, as a library that broke before keeping them would: both are dropped.
    pub fn with_failing_write(self, error: ReleaseError) -> Self {
        self.failure.replace(Some(error));
        self
    }

    /// Makes every `store_release` of the template refuse its name with `reason`, before it
    /// changes anything, as a store whose naming rules refuse it would. The double knows no
    /// such rule itself.
    pub fn with_unusable_name(mut self, template: &str, reason: NameRefusal) -> Self {
        let refused = (template.to_string(), reason);
        self.unusable_names.push(refused);
        self
    }

    /// The full id of the commit the library is at, as a project or a plan records it.
    pub fn commit(&self) -> String {
        self.history.borrow().commit()
    }

    /// What a refused write must leave as it was.
    pub fn history(&self) -> History {
        self.history.borrow().clone()
    }
}

fn released(version: Version, second: i64, commit: String) -> Release {
    Release {
        version,
        commit,
        released_at: ReleaseTime::from_unix_seconds(second),
    }
}

/// Full ids, as a real library gives them: 40 hex digits in lower case, `SHARED_PREFIX`, then
/// the commit's place, the first `01`.
fn commit_id(position: usize) -> String {
    format!("{SHARED_PREFIX}{:02x}{}", position + 1, "0".repeat(34))
}

impl ReleaseStore for MemoryLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let history = self.history.borrow();
        let of_template = history.releases.iter().filter(|(name, _)| name == template);
        Ok(of_template.map(|(_, release)| release.clone()).collect())
    }

    fn list_all_releases(&self) -> Result<AllReleases, StoreError> {
        let mut all = AllReleases::default();
        for (template, release) in &self.history.borrow().releases {
            all.add(template, Ok(release.clone()));
        }
        Ok(all)
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, OpenCommitError> {
        if !is_commit_id(commit) {
            return Ok(None);
        }
        let (history, wanted) = (self.history.borrow(), commit.to_ascii_lowercase());
        let mut fitting = history.fitting(&wanted);
        match (fitting.next(), fitting.next()) {
            (Some((commit, content)), None) => Ok(Some(LibraryAtCommit {
                commit,
                library: Box::new(content.clone()),
            })),
            (Some(_), Some(_)) => Err(OpenCommitError::Ambiguous {
                commit: commit.to_string(),
            }),
            (None, _) => Ok(None),
        }
    }
}

impl History {
    fn now(&self) -> &MemoryStore {
        self.commits.last().expect("a library has a first commit")
    }

    fn commit(&self) -> String {
        commit_id(self.commits.len() - 1)
    }

    /// Each commit whose full id starts with `prefix`, with that id.
    fn fitting<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (String, &'a MemoryStore)> {
        let with_ids = self.commits.iter().enumerate();
        let ids = with_ids.map(|(position, content)| (commit_id(position), content));
        ids.filter(move |(id, _)| id.starts_with(prefix))
    }

    fn mark(&mut self, template: &str, release: Release) {
        self.releases.push((template.to_string(), release));
    }
}
