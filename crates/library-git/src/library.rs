//! The local git library, read at one commit.

use std::path::Path;

use ctxm_core::library::{LibraryStore, StoreError};
use git2::{Oid, Repository, Tree};

use crate::error::{quoted, OpenError};
use crate::pin::{self, PinProblem};
use crate::tree::{collect_files, failure, find, template_names, Node};

/// Where the `local/` section keeps its templates and fragments, as repository paths.
pub(crate) const TEMPLATES: &str = "local/templates";
pub(crate) const FRAGMENTS: &str = "local/fragments";

/// A library repository pinned to one commit. Everything it answers is committed content at that
/// commit: reads never look at the working tree or the index. Only the three writes touch them,
/// storing a copy (`store_copy`), saving a description (`store_description`) and storing an
/// authored template (`store_template`), and each reads the index fresh from disk every time. No
/// `git` binary is used (ADR-009).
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
    /// pin must not move.
    pub fn open_at(path: &Path, commit: &str) -> Result<Self, OpenError> {
        let repository = open_repository(path)?;
        let found = pin::by_id(&repository, commit);
        let commit = found.map_err(|problem| pin_error(problem, path, commit))?;
        Ok(Self { repository, commit })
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
        match find(&self.root()?, path)? {
            Some(Node::File { id, .. }) => self.read_blob(path, id).map(Some),
            _ => Ok(None),
        }
    }

    fn read_blob(&self, path: &str, id: Oid) -> Result<Vec<u8>, StoreError> {
        let blob = self
            .repository
            .find_blob(id)
            .map_err(|error| failure(path, error))?;
        Ok(blob.content().to_vec())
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
        PinProblem::Unknown => OpenError::UnknownCommit { path, commit },
        PinProblem::Ambiguous => OpenError::AmbiguousCommit { path, commit },
    }
}

impl LibraryStore for GitLibrary {
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError> {
        let path = format!("{TEMPLATES}/{name}/template.toml");
        let Some(bytes) = self.file_bytes(&path)? else {
            return Ok(None);
        };
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| StoreError(format!("{} is not valid UTF-8", quoted(&path))))
    }

    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError> {
        let found = find(&self.root()?, &format!("{FRAGMENTS}/{path}"))?;
        Ok(found.is_some())
    }

    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError> {
        self.file_bytes(&format!("{FRAGMENTS}/{path}"))
    }

    fn is_executable(&self, path: &str) -> Result<bool, StoreError> {
        let found = find(&self.root()?, &format!("{FRAGMENTS}/{path}"))?;
        Ok(matches!(
            found,
            Some(Node::File {
                executable: true,
                ..
            })
        ))
    }

    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError> {
        let path = format!("{FRAGMENTS}/{directory}");
        let Some(Node::Directory(id)) = find(&self.root()?, &path)? else {
            return Ok(Vec::new());
        };
        let folder = self
            .repository
            .find_tree(id)
            .map_err(|error| failure(&path, error))?;
        let mut files = Vec::new();
        collect_files(
            &self.repository,
            &folder,
            &format!("{directory}/"),
            &mut files,
        )?;
        files.sort();
        Ok(files)
    }

    fn list_templates(&self) -> Result<Vec<String>, StoreError> {
        let Some(Node::Directory(id)) = find(&self.root()?, TEMPLATES)? else {
            return Ok(Vec::new());
        };
        let templates = self
            .repository
            .find_tree(id)
            .map_err(|error| failure(TEMPLATES, error))?;
        let mut names = template_names(&self.repository, &templates)?;
        names.sort();
        Ok(names)
    }
}
