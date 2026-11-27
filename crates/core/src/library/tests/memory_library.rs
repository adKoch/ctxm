//! Test support: an in-memory library with a past. It holds commits and releases and answers
//! as the versions port's contract says, so a core test sees what a real library would give.

use std::cell::RefCell;

use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    escaped, LibraryAtCommit, LibraryStore, NewRelease, Release, ReleaseError, ReleaseStore,
    ReleaseTime, ReleaseWriter, StoreError, Version, WriteError,
};

/// The first digits every commit id of a `MemoryLibrary` shares, so that an abbreviation of
/// them fits every commit, as a short prefix can in a real library.
pub const SHARED_PREFIX: &str = "c0de";

pub struct MemoryLibrary {
    history: RefCell<History>,
    /// What the next `store_release` answers instead of keeping what it stored.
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

/// The texts `ReleaseStore::open_commit` takes for a commit id.
fn is_commit_id(text: &str) -> bool {
    (4..=40).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl ReleaseStore for MemoryLibrary {
    fn list_releases(&self, template: &str) -> Result<Vec<Release>, StoreError> {
        let history = self.history.borrow();
        let of_template = history.releases.iter().filter(|(name, _)| name == template);
        Ok(of_template.map(|(_, release)| release.clone()).collect())
    }

    fn open_commit(&self, commit: &str) -> Result<Option<LibraryAtCommit<'_>>, StoreError> {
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
            (Some(_), Some(_)) => Err(StoreError(format!(
                "`{}` fits several commits",
                escaped(commit)
            ))),
            (None, _) => Ok(None),
        }
    }
}

impl ReleaseWriter for MemoryLibrary {
    /// Made on a copy of the history that replaces it once everything is stored, so a refusal
    /// or a failure leaves it as it was. The store's clock shows second 0 for every release.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError> {
        let mut staged = self.history();
        staged.check_release(release)?;
        staged.commit_manifest(release);
        let stored = released(release.version.clone(), 0, staged.commit());
        staged.mark(&release.template, stored.clone());
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        self.history.replace(staged);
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

    /// Each commit whose full id starts with `prefix`, with that id.
    fn fitting<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (String, &'a MemoryStore)> {
        let with_ids = self.commits.iter().enumerate();
        let ids = with_ids.map(|(position, content)| (commit_id(position), content));
        ids.filter(move |(id, _)| id.starts_with(prefix))
    }

    fn mark(&mut self, template: &str, release: Release) {
        self.releases.push((template.to_string(), release));
    }

    fn holds_template(&self, template: &str) -> bool {
        let read = self
            .now()
            .read_template(template)
            .expect("a memory store reads");
        read.is_some()
    }

    fn has_release(&self, template: &str, version: &Version) -> bool {
        let mut of_template = self.releases.iter().filter(|(name, _)| name == template);
        of_template.any(|(_, release)| release.version == *version)
    }

    fn check_release(&self, release: &NewRelease) -> Result<(), ReleaseError> {
        let (template, version) = (release.template.clone(), release.version.clone());
        let (read_at, current) = (release.read_at.clone(), self.commit());
        if read_at != current {
            return Err(WriteError::Stale { read_at, current }.into());
        }
        if !self.holds_template(&template) {
            return Err(WriteError::UnknownTemplate(template).into());
        }
        if self.has_release(&template, &version) {
            return Err(ReleaseError::AlreadyReleased { template, version });
        }
        Ok(())
    }

    /// Every release is a commit of its own, also when its text equals the stored one.
    fn commit_manifest(&mut self, release: &NewRelease) {
        let changed = self.now().clone();
        self.commits
            .push(changed.with_template(&release.template, &release.manifest));
    }
}

/// The library as it is now: the content of its last commit.
impl LibraryStore for MemoryLibrary {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.history.borrow().now().read_template(name)
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        self.history.borrow().now().fragment_exists(path)
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.history.borrow().now().read_fragment(path)
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        self.history.borrow().now().is_executable(path)
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        self.history.borrow().now().list_fragment_files(directory)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        self.history.borrow().now().list_templates()
    }
}
