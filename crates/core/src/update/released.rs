//! A managed file the template no longer has. The template's part goes when the user never
//! edited the file: a file the apply created is removed, one that existed before is restored to
//! its base; it is no longer managed. An edited (or deleted) file stays as it is and is reported.
//! It stays managed, with its stored copies, when it existed before the first apply: the base is
//! the only copy of the user's original (ADR-004: the original is recoverable, by unapply).

use crate::apply::code::risks_of;
use crate::handler::Warning;
use crate::history::{
    read_base, read_rendered, ManagedFile, ProjectFile, ProjectFiles, Release, ReleasedFile,
};

use super::error::UpdateError;
use super::files::{FileInputs, FileUpdate, Record, Review};
use super::plan::{UpdateChange, UpdatedFile};

pub(super) fn release(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    warnings: Vec<Warning>,
) -> Result<FileUpdate, UpdateError> {
    let inputs = FileInputs {
        path: managed.path.clone(),
        current: project.read(&managed.path)?,
        stored_rendered: Some(read_rendered(project, managed)?),
        combined_onto: None,
    };
    let release = release_of(project, managed, &inputs)?;
    let mut file = updated_file(managed, &inputs, &release);
    file.warnings = warnings;
    let record = record_of(managed, release);
    Ok(FileUpdate {
        record,
        review: Review { file, inputs },
    })
}

/// An edited file with a base is held in the history as it was, so its base copy stays.
fn record_of(managed: &ManagedFile, release: Release) -> Record {
    if release == Release::Keep && managed.has_base {
        return Record::Held(managed.clone());
    }
    Record::Released(ReleasedFile {
        path: managed.path.clone(),
        file: release,
    })
}

fn release_of(
    project: &dyn ProjectFiles,
    managed: &ManagedFile,
    inputs: &FileInputs,
) -> Result<Release, UpdateError> {
    let Some(current) = inputs
        .current
        .as_ref()
        .filter(|file| is_unedited(file, inputs))
    else {
        return Ok(Release::Keep);
    };
    Ok(match read_base(project, managed)? {
        Some(bytes) => Release::Restore {
            bytes,
            executable: current.executable,
            // An update keeps the bit; only an unapply restores the original flag (TSK-040).
            original_flag: false,
        },
        None => Release::Remove,
    })
}

fn is_unedited(current: &ProjectFile, inputs: &FileInputs) -> bool {
    inputs.stored_rendered.as_deref() == Some(current.bytes.as_slice())
}

fn updated_file(managed: &ManagedFile, inputs: &FileInputs, release: &Release) -> UpdatedFile {
    let current = inputs.current.as_ref();
    let after = after_release(release, current);
    let risks = after.content.as_ref().map_or_else(Vec::new, |bytes| {
        risks_of(&managed.path, bytes, after.executable)
    });
    UpdatedFile {
        path: managed.path.clone(),
        change: after.change,
        merge_type: Some(managed.merge_type),
        before: current.map(|file| file.bytes.clone()),
        content: after.content,
        executable: after.executable,
        conflicted: managed.conflicted && after.change == UpdateChange::Keep,
        risks,
        warnings: Vec::new(),
    }
}

struct After {
    change: UpdateChange,
    content: Option<Vec<u8>>,
    executable: bool,
}

fn after_release(release: &Release, current: Option<&ProjectFile>) -> After {
    match release {
        Release::Remove => After {
            change: UpdateChange::Drop,
            content: None,
            executable: false,
        },
        Release::Restore {
            bytes, executable, ..
        } => After {
            change: UpdateChange::Drop,
            content: Some(bytes.clone()),
            executable: *executable,
        },
        Release::Keep => After {
            change: UpdateChange::Keep,
            content: current.map(|file| file.bytes.clone()),
            executable: current.is_some_and(|file| file.executable),
        },
    }
}
