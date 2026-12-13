//! The library as one commit holds it: every read of `LibraryStore`, answered from the commit's
//! tree. The pinned library (`library.rs`) and the library at a release or at a commit
//! (`releases.rs`) both read through it, so a version is read by the rules the pin is read by:
//! committed content only, and no symlink followed.

use ctxm_core::library::{LibraryStore, StoreError};
use git2::{Oid, Repository, Tree};

use crate::error::quoted;
use crate::library::{FRAGMENTS, PRESETS, TEMPLATES};
use crate::tree::{collect_files, failure, find, preset_names, template_names, Node};

/// One commit of a library repository, read as a library. It borrows the repository, so it
/// lives no longer than the `GitLibrary` that gave it.
pub(crate) struct LibraryAt<'repository> {
    repository: &'repository Repository,
    commit: Oid,
    /// What the commit is to the reader (`"the pinned commit"`), for a message about it.
    described_as: &'static str,
}

impl<'repository> LibraryAt<'repository> {
    /// `commit` is the id of a commit the repository holds: the caller found it there.
    pub(crate) fn new(
        repository: &'repository Repository,
        commit: Oid,
        described_as: &'static str,
    ) -> Self {
        Self {
            repository,
            commit,
            described_as,
        }
    }

    fn root(&self) -> Result<Tree<'repository>, StoreError> {
        let commit = self
            .repository
            .find_commit(self.commit)
            .map_err(|error| failure(self.described_as, error))?;
        commit
            .tree()
            .map_err(|error| failure(self.described_as, error))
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

impl LibraryStore for LibraryAt<'_> {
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
            self.repository,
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
        let mut names = template_names(self.repository, &templates)?;
        names.sort();
        Ok(names)
    }

    fn read_preset(&self, name: &str) -> Result<Option<String>, StoreError> {
        let root = self.root()?;
        if !matches!(find(&root, PRESETS)?, Some(Node::Directory(_))) {
            return Ok(None);
        }
        let path = format!("{PRESETS}/{name}.toml");
        let Some(bytes) = self.file_bytes(&path)? else {
            return Ok(None);
        };
        String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| StoreError(format!("{} is not valid UTF-8", quoted(&path))))
    }

    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        let Some(Node::Directory(id)) = find(&self.root()?, PRESETS)? else {
            return Ok(Vec::new());
        };
        let presets = self
            .repository
            .find_tree(id)
            .map_err(|error| failure(PRESETS, error))?;
        let mut names = preset_names(&presets);
        names.sort();
        Ok(names)
    }
}
