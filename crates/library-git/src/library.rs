//! The local git library, read at one commit.

use std::path::Path;

use ctxm_core::library::{LibraryStore, StoreError};
use git2::{Commit, Oid, Repository, Tree};

use crate::error::OpenError;
use crate::tree::{failure, find, template_names, Node};

/// Where the `local/` section keeps its templates and fragments, as repository paths.
const TEMPLATES: &str = "local/templates";
const FRAGMENTS: &str = "local/fragments";

/// A library repository pinned to one commit. Everything it answers is committed content at that
/// commit: the working tree and the index are never read, and no `git` binary is used (ADR-009).
pub struct GitLibrary {
    repository: Repository,
    commit: Oid,
}

impl GitLibrary {
    /// Opens the repository at `path`, pinned to its current commit (`HEAD`).
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        Self::open_at(path, "HEAD")
    }

    /// Opens the repository at `path`, pinned to `commit` (a full or abbreviated id).
    pub fn open_at(path: &Path, commit: &str) -> Result<Self, OpenError> {
        let repository = Repository::open(path).map_err(|error| OpenError::NotARepository {
            path: path.to_path_buf(),
            reason: error.message().to_string(),
        })?;
        let pinned = resolve(&repository, commit).ok_or_else(|| OpenError::UnknownCommit {
            path: path.to_path_buf(),
            commit: commit.to_string(),
        })?;
        Ok(Self {
            commit: pinned,
            repository,
        })
    }

    /// The commit this library is pinned to, for recording a pin.
    pub fn commit(&self) -> String {
        self.commit.to_string()
    }

    fn root(&self) -> Result<Tree<'_>, StoreError> {
        let commit = self
            .repository
            .find_commit(self.commit)
            .map_err(|error| failure("the pinned commit", error))?;
        commit
            .tree()
            .map_err(|error| failure("the pinned commit", error))
    }

    fn file_bytes(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        match find(&self.repository, &self.root()?, path)? {
            Some(Node::File(blob)) => Ok(Some(blob.content().to_vec())),
            _ => Ok(None),
        }
    }
}

fn resolve(repository: &Repository, commit: &str) -> Option<Oid> {
    let object = repository.revparse_single(commit).ok()?;
    object
        .peel_to_commit()
        .ok()
        .map(|found: Commit<'_>| found.id())
}

impl LibraryStore for GitLibrary {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        let path = format!("{TEMPLATES}/{name}/template.toml");
        let Some(bytes) = self.file_bytes(&path)? else {
            return Ok(None);
        };
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| StoreError(format!("{path} is not valid UTF-8")))
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        let found = find(
            &self.repository,
            &self.root()?,
            &format!("{FRAGMENTS}/{path}"),
        )?;
        Ok(found.is_some())
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.file_bytes(&format!("{FRAGMENTS}/{path}"))
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        let root = self.root()?;
        let Some(Node::Directory(templates)) = find(&self.repository, &root, TEMPLATES)? else {
            return Ok(Vec::new());
        };
        let mut names = template_names(&self.repository, &templates)?;
        names.sort();
        Ok(names)
    }
}
