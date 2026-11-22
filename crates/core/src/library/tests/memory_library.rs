//! Test support: an in-memory library with a past. It holds commits and releases and answers
//! as the versions port's contract says, so a core test sees what a real library would give.

use std::cell::RefCell;

use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    LibraryStore, NewRelease, Release, ReleaseError, ReleaseStore, ReleaseTime, ReleaseWriter,
    StoreError, Version, WriteError,
};

/// A commit id no `MemoryLibrary` holds.
const LOST_COMMIT: &str = "ffffffffffffffffffffffffffffffffffffffff";

pub struct MemoryLibrary {
    history: RefCell<History>,
    /// The second the store's clock shows: the release time of a stored release.
    clock: i64,
    /// What the next `store_release` answers instead of storing.
    failure: RefCell<Option<ReleaseError>>,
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
            clock: 0,
            failure: RefCell::new(None),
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

    /// A release whose commit the library does not hold.
    pub fn with_lost_release(mut self, template: &str, version_text: &str) -> Self {
        let release = released(version(version_text), 0, LOST_COMMIT.to_string());
        self.history.get_mut().mark(template, release);
        self
    }

    /// Sets the clock that gives a stored release its time.
    pub fn with_clock_at(mut self, second: i64) -> Self {
        self.clock = second;
        self
    }

    /// Makes the next `store_release` fail with `error`, as a library that broke would.
    pub fn with_failing_write(self, error: ReleaseError) -> Self {
        self.failure.replace(Some(error));
        self
    }

    /// The id of the commit the library is at, as a project or a plan records it.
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

/// Full ids, as a real library gives them: 40 hex digits, the first commit `…01`.
fn commit_id(position: usize) -> String {
    format!("{:040x}", position + 1)
}

impl ReleaseStore for MemoryLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let history = self.history.borrow();
        let of_template = |(name, _): &&(String, Release)| name == template;
        let releases = history.releases.iter().filter(of_template);
        Ok(releases.map(|(_, release)| release.clone()).collect())
    }

    /// Only a full commit id finds a commit: a release's name or any other text finds none.
    fn open_commit(&self, commit: &str) -> Result<Option<Box<dyn LibraryStore + '_>>, StoreError> {
        let history = self.history.borrow();
        let mut commits = history.commits.iter().enumerate();
        let found = commits.find(|(position, _)| commit_id(*position) == commit);
        Ok(found.map(|(_, content)| Box::new(content.clone()) as Box<dyn LibraryStore>))
    }
}

impl ReleaseWriter for MemoryLibrary {
    /// Everything is checked before anything changes, so a refusal leaves the history as it
    /// was.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError> {
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        let mut history = self.history.borrow_mut();
        history.check_release(release)?;
        history.commit_manifest(release);
        let stored = released(release.version.clone(), self.clock, history.commit());
        history.mark(&release.template, stored.clone());
        Ok(stored)
    }
}

impl History {
    fn now(&self) -> &MemoryStore {
        self.commits.last().expect("a library has a first commit")
    }

    fn commit(&self) -> String {
        commit_id(self.commits.len() - 1)
    }

    fn mark(&mut self, template: &str, release: Release) {
        self.releases.push((template.to_string(), release));
    }

    fn manifest_now(&self, template: &str) -> Option<String> {
        let read = self.now().read_template(template);
        read.expect("a memory store reads")
    }

    fn has_release(&self, template: &str, version: &Version) -> bool {
        let same =
            |(name, release): &(String, Release)| name == template && release.version == *version;
        self.releases.iter().any(same)
    }

    fn check_release(&self, release: &NewRelease) -> Result<(), ReleaseError> {
        let (template, version) = (release.template.clone(), release.version.clone());
        let (read_at, current) = (release.read_at.clone(), self.commit());
        if read_at != current {
            return Err(WriteError::Stale { read_at, current }.into());
        }
        if self.manifest_now(&template).is_none() {
            return Err(WriteError::UnknownTemplate(template).into());
        }
        if self.has_release(&template, &version) {
            return Err(ReleaseError::AlreadyReleased { template, version });
        }
        Ok(())
    }

    /// A released text equal to the stored one makes no commit.
    fn commit_manifest(&mut self, release: &NewRelease) {
        let (template, manifest) = (&release.template, &release.manifest);
        if self.manifest_now(template).as_ref() == Some(manifest) {
            return;
        }
        let changed = self.now().clone().with_template(template, manifest);
        self.commits.push(changed);
    }
}
