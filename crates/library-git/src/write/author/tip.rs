//! The branch's tip a save builds on: what it holds on each path the plan touches, and the check
//! that a new path is free there.

use std::path::Path;

use ctxm_core::library::{AuthorKind, AuthorPlan, WriteError};
use git2::{ErrorCode, FileMode, Index, ObjectType, Oid, Repository, Tree};

use super::super::failed;
use super::changes::{malformed, new_files, Change, Committed};
use crate::library::TEMPLATES;
use crate::placement::{occupied_in, Placement};

pub(super) struct Tip<'a> {
    pub repository: &'a Repository,
    pub tree: &'a Tree<'a>,
}

impl Tip<'_> {
    /// An edit needs the template's regular `template.toml`, whose mode it keeps; a new template
    /// must not have one yet. `None`: an edit that leaves the file as it is.
    pub fn manifest_change<'p>(
        &self,
        plan: &'p AuthorPlan,
    ) -> Result<Option<Change<'p>>, WriteError> {
        let path = format!("{TEMPLATES}/{}/template.toml", plan.template);
        let before = self.committed(&path)?;
        match (plan.kind, &before) {
            (AuthorKind::Edit, None) => Err(WriteError::UnknownTemplate(plan.template.clone())),
            (AuthorKind::New, Some(_)) => Err(WriteError::Occupied(path)),
            (AuthorKind::Edit, Some(_)) if !plan.manifest_changed => Ok(None),
            _ => {
                let executable = before.as_ref().is_some_and(|file| file.executable);
                let after = placement(path.clone(), plan.manifest.as_bytes(), executable);
                Ok(Some(Change {
                    path,
                    before,
                    after: Some(after),
                }))
            }
        }
    }

    pub fn written<'p>(
        &self,
        path: String,
        bytes: &'p [u8],
        executable: bool,
    ) -> Result<Change<'p>, WriteError> {
        Ok(Change {
            before: self.committed(&path)?,
            after: Some(placement(path.clone(), bytes, executable)),
            path,
        })
    }

    pub fn removed<'p>(&self, path: String) -> Result<Change<'p>, WriteError> {
        match self.committed(&path)? {
            Some(before) => Ok(Change {
                path,
                before: Some(before),
                after: None,
            }),
            None => Err(malformed(&format!("`{path}` is no file to remove"))),
        }
    }

    /// The tip must not use a new path, nor a folder or file on the way to it: a symlink or a
    /// folder there is no file the save may replace.
    pub fn refuse_if_occupied(&self, changes: &[Change<'_>]) -> Result<(), WriteError> {
        let new: Vec<Placement<'_>> = new_files(changes).collect();
        let mut index = Index::new().map_err(failed)?;
        index.read_tree(self.tree).map_err(failed)?;
        match occupied_in(&index, &new) {
            Some(path) => Err(WriteError::Occupied(path)),
            None => Ok(()),
        }
    }

    /// The regular file at `path`; `None` when there is none, or something else stands there.
    fn committed(&self, path: &str) -> Result<Option<Committed>, WriteError> {
        let entry = match self.tree.get_path(Path::new(path)) {
            Ok(entry) => entry,
            Err(error) if error.code() == ErrorCode::NotFound => return Ok(None),
            Err(error) => return Err(failed(error)),
        };
        let mode = entry.filemode();
        let executable = mode == i32::from(FileMode::BlobExecutable);
        if !executable && mode != i32::from(FileMode::Blob) {
            return Ok(None);
        }
        let blob = self.repository.find_blob(entry.id()).map_err(failed)?;
        Ok(Some(Committed {
            id: entry.id(),
            executable,
            bytes: blob.content().to_vec(),
        }))
    }
}

fn placement(path: String, bytes: &[u8], executable: bool) -> Placement<'_> {
    let id = Oid::hash_object(ObjectType::Blob, bytes).expect("hashing a buffer cannot fail");
    Placement {
        path,
        bytes,
        id,
        executable,
    }
}
