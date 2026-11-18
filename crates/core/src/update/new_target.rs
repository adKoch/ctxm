//! A target the history does not list: planned as an apply plans it.

use crate::apply::targets::Target;
use crate::apply::{applied_file, managed_file, planned_file, ChangeKind, PlannedFile};

use super::files::{FileInputs, FileUpdate, Record, Review, Save};
use super::plan::{UpdateChange, UpdatedFile};

/// `templates` are the project's templates that write the target.
pub(super) fn plan(templates: Vec<String>, target: Target) -> FileUpdate {
    let record = record_of(&templates, &target);
    let inputs = FileInputs {
        path: target.path.clone(),
        current: target.before.clone(),
        stored_rendered: None,
        combined_onto: target.before.clone(),
    };
    let file = updated_file(planned_file(target));
    FileUpdate {
        record,
        review: Review { file, inputs },
    }
}

fn record_of(templates: &[String], target: &Target) -> Record {
    let Some(managed) = managed_file(templates, target) else {
        return Record::NotManaged;
    };
    let save = Save::Written(applied_file(target));
    Record::Managed { managed, save }
}

fn updated_file(planned: PlannedFile) -> UpdatedFile {
    UpdatedFile {
        path: planned.path,
        change: change_of(planned.change),
        merge_type: planned.merge_type,
        content: Some(planned.content),
        before: planned.before,
        executable: planned.executable,
        conflicted: false,
        risks: planned.risks,
        warnings: planned.warnings,
    }
}

fn change_of(change: ChangeKind) -> UpdateChange {
    match change {
        ChangeKind::Create => UpdateChange::Create,
        ChangeKind::Modify => UpdateChange::Modify,
        ChangeKind::Unchanged => UpdateChange::Unchanged,
        ChangeKind::Skip => UpdateChange::Skip,
    }
}
