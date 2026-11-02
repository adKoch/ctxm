//! The files an authored template's save touches, each with what the branch's tip holds there
//! and what it becomes. The plan is checked again against the tip, because the port can be handed
//! a plan the core did not make.

use std::collections::HashSet;

use ctxm_core::library::{check_storable, AuthorPlan, WriteError};
use git2::{Commit, Oid, Repository};

use super::super::failed;
use super::tip::Tip;
use crate::library::FRAGMENTS;
use crate::placement::Placement;

/// A regular file of the tip's tree, with its content.
pub(super) struct Committed {
    pub id: Oid,
    pub executable: bool,
    pub bytes: Vec<u8>,
}

/// One path of the save: `before` is the tip's file there (`None`: a new path), `after` the file
/// it becomes (`None`: removed).
pub(super) struct Change<'a> {
    pub path: String,
    pub before: Option<Committed>,
    pub after: Option<Placement<'a>>,
}

impl Change<'_> {
    /// The index entry of the file as the tip holds it.
    pub fn committed_entry(&self) -> Option<Placement<'_>> {
        let before = self.before.as_ref()?;
        Some(Placement {
            path: self.path.clone(),
            bytes: &before.bytes,
            id: before.id,
            executable: before.executable,
        })
    }

    pub fn is_new(&self) -> bool {
        self.before.is_none()
    }
}

/// The plan's paths against the tip: its `template.toml` (when it changes), its writes, then its
/// removals. Refuses a malformed plan (`Failed`), an edit of no local template, and a new path the
/// tip already uses (`Occupied`).
pub(super) fn collect<'a>(
    repository: &Repository,
    parent: &Commit<'_>,
    plan: &'a AuthorPlan,
) -> Result<Vec<Change<'a>>, WriteError> {
    check_names(plan)?;
    let tree = parent.tree().map_err(failed)?;
    let tip = Tip {
        repository,
        tree: &tree,
    };
    let mut changes = Vec::new();
    if let Some(manifest) = tip.manifest_change(plan)? {
        changes.push(manifest);
    }
    for write in &plan.writes {
        let path = format!("{FRAGMENTS}/{}", write.path);
        changes.push(tip.written(path, &write.bytes, write.executable)?);
    }
    for removal in &plan.removals {
        changes.push(tip.removed(format!("{FRAGMENTS}/{removal}"))?);
    }
    refuse_twice(&changes)?;
    tip.refuse_if_occupied(&changes)?;
    Ok(changes)
}

/// The names go into the reason raw: `WriteError` escapes the whole reason when it is printed.
fn check_names(plan: &AuthorPlan) -> Result<(), WriteError> {
    let writes = plan.writes.iter().map(|write| &write.path);
    let names = std::iter::once(&plan.template)
        .chain(writes)
        .chain(&plan.removals);
    for name in names {
        check_storable(name).map_err(|problem| malformed(&format!("`{name}`: {problem}")))?;
    }
    let own = format!("{}/", plan.template);
    match plan.removals.iter().find(|path| !path.starts_with(&own)) {
        Some(path) => Err(malformed(&format!("`{path}` is no own fragment to remove"))),
        None => Ok(()),
    }
}

fn refuse_twice(changes: &[Change<'_>]) -> Result<(), WriteError> {
    let mut seen = HashSet::new();
    match changes.iter().find(|change| !seen.insert(&change.path)) {
        Some(change) => Err(malformed(&format!("`{}` is changed twice", change.path))),
        None => Ok(()),
    }
}

pub(super) fn malformed(reason: &str) -> WriteError {
    WriteError::Failed(format!("the plan is malformed: {reason}"))
}

/// The files the save puts on paths the tip does not use, as placements of their own.
pub(super) fn new_files<'c>(changes: &'c [Change<'_>]) -> impl Iterator<Item = Placement<'c>> {
    changes
        .iter()
        .filter(|change| change.is_new())
        .filter_map(|change| change.after.as_ref())
        .map(|after| Placement {
            path: after.path.clone(),
            bytes: after.bytes,
            id: after.id,
            executable: after.executable,
        })
}
