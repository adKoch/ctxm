//! A managed file the whole still has: merged three ways and recorded with the new render and
//! the templates that write it now.

use crate::apply::code::risks_of;
use crate::apply::targets::Target;
use crate::history::{
    read_rendered, AppliedFile, BaseCopy, ManagedFile, ProjectFile, ProjectFiles, RenderedCopy,
};

use super::error::UpdateError;
use super::files::{Before, FileInputs, FileUpdate, Record, Review, Save};
use super::merge::{merge_file, Sides};
use super::plan::{UpdateChange, UpdatedFile};

pub(super) fn update(
    before: &Before,
    managed: &ManagedFile,
    theirs: Target,
) -> Result<FileUpdate, UpdateError> {
    let inputs = inputs_of(before.project, managed, &theirs)?;
    let after = After::of(managed, &inputs, &theirs);
    let managed_after = ManagedFile {
        templates: before.templates_of(&managed.path),
        ..managed.clone()
    };
    let record = record_of(&managed_after, &theirs, &after);
    let file = updated_file(managed, theirs, after);
    Ok(FileUpdate {
        record,
        review: Review { file, inputs },
    })
}

fn inputs_of(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    theirs: &Target,
) -> Result<FileInputs, UpdateError> {
    Ok(FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        stored_rendered: Some(read_rendered(project, managed)?),
        combined_onto: theirs.before.clone(),
    })
}

fn sides<'a>(managed: &'a ManagedFile, inputs: &'a FileInputs, theirs: &'a Target) -> Sides<'a> {
    Sides {
        path: &managed.path,
        base: inputs.stored_rendered.as_deref().unwrap_or_default(),
        ours: inputs.current.as_ref().map(|file| file.bytes.as_slice()),
        theirs: &theirs.content,
    }
}

/// The file after the update.
struct After {
    /// The file on disk before the update.
    before: Option<Vec<u8>>,
    content: Option<Vec<u8>>,
    /// An update never clears a bit, as an apply never does: the file's flag or the new
    /// fragments'.
    executable: bool,
    conflicted: bool,
    change: UpdateChange,
}

impl After {
    fn of(managed: &ManagedFile, inputs: &FileInputs, theirs: &Target) -> Self {
        let merged = merge_file(&sides(managed, inputs, theirs));
        let current = inputs.current.as_ref();
        let executable = current.is_some_and(|file| file.executable) || theirs.executable;
        let change = change_of(current, merged.content.as_deref(), executable);
        Self {
            before: current.map(|file| file.bytes.clone()),
            content: merged.content,
            executable,
            conflicted: merged.conflicted || managed.conflicted,
            change,
        }
    }
}

fn change_of(
    current: Option<&ProjectFile>,
    after: Option<&[u8]>,
    executable: bool,
) -> UpdateChange {
    let (Some(current), Some(after)) = (current, after) else {
        return UpdateChange::Unchanged;
    };
    if current.bytes == after && current.executable == executable {
        UpdateChange::Unchanged
    } else {
        UpdateChange::Modify
    }
}

fn record_of(managed: &ManagedFile, theirs: &Target, after: &After) -> Record {
    let managed_after = ManagedFile {
        merge_type: theirs.merge_type.unwrap_or(managed.merge_type),
        executable: after.executable,
        conflicted: after.conflicted,
        ..managed.clone()
    };
    let save = save_of(managed, theirs, after);
    Record::Managed {
        managed: managed_after,
        save,
    }
}

/// A file whose bytes and flag stay is not written: a deleted one is not brought back.
fn save_of(managed: &ManagedFile, theirs: &Target, after: &After) -> Save {
    let rendered = theirs.content.clone();
    let path = managed.path.clone();
    let written = after
        .content
        .as_ref()
        .filter(|_| after.change == UpdateChange::Modify);
    let Some(merged) = written else {
        return Save::Untouched(RenderedCopy { path, rendered });
    };
    let base = if managed.has_base {
        BaseCopy::Keep
    } else {
        BaseCopy::None
    };
    Save::Written(AppliedFile {
        path,
        merged: merged.clone(),
        base,
        rendered,
    })
}

fn updated_file(managed: &ManagedFile, theirs: Target, after: After) -> UpdatedFile {
    let risks = match &after.content {
        Some(content) => risks_of(&managed.path, content, after.executable),
        None => Vec::new(),
    };
    UpdatedFile {
        path: managed.path.clone(),
        change: after.change,
        merge_type: theirs.merge_type,
        before: after.before,
        content: after.content,
        executable: after.executable,
        conflicted: after.conflicted,
        risks,
        warnings: theirs.warnings,
    }
}
