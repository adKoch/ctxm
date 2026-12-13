//! The local git library, read at one commit.

use std::path::Path;

use ctxm_core::library::{LibraryStore, StoreError};
use git2::{Oid, Repository};

use crate::error::OpenError;
use crate::library_at::LibraryAt;
use crate::pin::{self, PinProblem};

/// Where the `local/` section keeps its templates, fragments, and presets, as repository paths.
pub(crate) const TEMPLATES: &str = "local/templates";
pub(crate) const FRAGMENTS: &str = "local/fragments";
pub(crate) const PRESETS: &str = "local/presets";
/// The commit the library reads, in its messages.
const PINNED_COMMIT: &str = "the pinned commit";

/// A library repository pinned to one commit. Everything it answers as a `LibraryStore` is
/// committed content at that commit: reads never look at the working tree or the index. Only the
/// three writes touch them, storing a copy (`store_copy`), saving a description
/// (`store_description`) and storing an authored template (`store_template`), and each reads the
/// index fresh from disk every time. No `git` binary is used (ADR-009).
///
/// As a `ReleaseStore` (`releases.rs`) it answers for the whole repository, whatever the pin:
/// which versions of a template are released, and the library as it was at any commit.
pub struct GitLibrary {
    pub(crate) repository: Repository,
    commit: Oid,
}

impl GitLibrary {
    /// Opens the repository at `path`, pinned to its current commit (`HEAD`).
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let repository = open_repository(path)?;
        let commit = pin::current(&repository).ok_or_else(|| OpenError::UnknownCommit {
            path: path.to_path_buf(),
            commit: "HEAD".to_string(),
        })?;
        Ok(Self { repository, commit })
    }

    /// Opens the repository at `path`, pinned to `commit`: a full or abbreviated (4 to 40
    /// digits) commit id. Branch names, tags and revision expressions are refused, because a
    /// pin must not move; so is the id of anything but a commit, an annotated tag's too
    /// (`UnknownCommit`). An abbreviation is `AmbiguousCommit` only when it fits several
    /// commits, as the versions port's `open_commit` counts them (`pin.rs`).
    pub fn open_at(path: &Path, commit: &str) -> Result<Self, OpenError> {
        let repository = open_repository(path)?;
        let found = pin::commit_with_id(&repository, commit);
        let commit = found.map_err(|problem| pin_error(problem, path, commit))?;
        Ok(Self { repository, commit })
    }

    /// The commit this library is pinned to, for recording a pin.
    pub fn commit(&self) -> String {
        self.commit.to_string()
    }

    /// The library as the pinned commit holds it.
    fn pinned(&self) -> LibraryAt<'_> {
        LibraryAt::new(&self.repository, self.commit, PINNED_COMMIT)
    }
}

fn open_repository(path: &Path) -> Result<Repository, OpenError> {
    Repository::open(path).map_err(|error| OpenError::NotARepository {
        path: path.to_path_buf(),
        reason: error.message().to_string(),
    })
}

fn pin_error(problem: PinProblem, path: &Path, commit: &str) -> OpenError {
    let (path, commit) = (path.to_path_buf(), commit.to_string());
    match problem {
        PinProblem::NotAnId => OpenError::NotACommitId { path, commit },
        // `OpenError` has no word for a failed read, so a pin git cannot read is unknown.
        PinProblem::Unknown | PinProblem::Unreadable(_) => {
            OpenError::UnknownCommit { path, commit }
        }
        PinProblem::Ambiguous => OpenError::AmbiguousCommit { path, commit },
    }
}

/// Every read is the pinned commit's (`library_at.rs`).
impl LibraryStore for GitLibrary {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.pinned().read_template(name)
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        self.pinned().fragment_exists(path)
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.pinned().read_fragment(path)
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        self.pinned().is_executable(path)
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        self.pinned().list_fragment_files(directory)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        self.pinned().list_templates()
    }

    fn read_preset(&self, name: &str) -> Result<Option<String>, StoreError> {
        self.pinned().read_preset(name)
    }

    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        self.pinned().list_presets()
    }
}
