//! The records of a review: an apply's, an update's and an unapply's plan, file by file.

use ctxm_core::apply::{ApplyPlan, ChangeKind, CodeRisk, PlannedFile};
use ctxm_core::handler::Warning;
use ctxm_core::history::AppliedTemplate;
use ctxm_core::unapply::{UnappliedFile, UnapplyChange, UnapplyPlan};
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use super::{plan_clashes, record, FileMode};

/// The records of an apply's review, in order: `plan <template> <source> <commit> <identifier>
/// <changes that can run code>`, a `clash` record per pair of pins writing one entry,
/// then per file `change <path> <change> <merge-type|none> <executable|plain>`, a `mark <path>
/// <reason>` per reason a created or modified file can run code, and a `warning <path> <kind>`
/// per handler warning.
pub fn apply_plan(plan: &ApplyPlan, template: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![plan_record(
        template,
        plan.id(),
        plan.code_running_changes(),
    )];
    lines.extend(plan_clashes(plan.clashes()));
    lines.extend(plan.files().iter().flat_map(file_records));
    lines
}

fn plan_record(template: &AppliedTemplate, id: &str, code_running: usize) -> String {
    let label = template.label();
    let count = code_running.to_string();
    let fields = [
        label.as_str(),
        &template.source,
        template.pin.commit(),
        id,
        &count,
    ];
    record("plan", &fields)
}

fn file_records(file: &PlannedFile) -> Vec<String> {
    facts_records(&planned_facts(file))
}

fn planned_facts(file: &PlannedFile) -> FileFacts<'_> {
    FileFacts {
        path: &file.path,
        change: file.change.name(),
        merge_type: file.merge_type,
        executable: file.executable,
        clears_executable: false,
        conflicted: false,
        marks: marks(file),
        warnings: &file.warnings,
    }
}

/// What the records of one file say, whichever command planned it.
struct FileFacts<'a> {
    path: &'a str,
    change: &'static str,
    merge_type: Option<MergeType>,
    executable: bool,
    /// The change removes the executable bit: the mode is `cleared` (an unapply's restore).
    clears_executable: bool,
    conflicted: bool,
    marks: &'a [CodeRisk],
    warnings: &'a [Warning],
}

/// `change`, then `conflict` when the file is left conflicted, its `mark`s and `warning`s.
fn facts_records(file: &FileFacts) -> Vec<String> {
    let path = file.path;
    let mut lines = vec![change_record(file)];
    if file.conflicted {
        lines.push(conflict(path));
    }
    let marked = file.marks.iter();
    lines.extend(marked.map(|risk| record("mark", &[path, risk.name()])));
    let warned = file.warnings.iter();
    lines.extend(warned.map(|warning| record("warning", &[path, warning.kind.name()])));
    lines
}

fn change_record(file: &FileFacts) -> String {
    let merge_type = file.merge_type.map_or("none", |kind| kind.name());
    let mode = FileMode::of(file.executable, file.clears_executable).word();
    record("change", &[file.path, file.change, merge_type, mode])
}

/// `conflict <path>`: a file the update leaves conflicted, or one still conflicted.
pub fn conflict(path: &str) -> String {
    record("conflict", &[path])
}

/// The reasons a file can run code that the review marks: only a file the apply creates or
/// modifies is marked, as `ApplyPlan::code_running_changes` counts.
pub fn marks(file: &PlannedFile) -> &[CodeRisk] {
    match file.change {
        ChangeKind::Create | ChangeKind::Modify => &file.risks,
        ChangeKind::Unchanged | ChangeKind::Skip => &[],
    }
}

/// The records of an update's review: the `plan` record as an apply's, with the commit the
/// update goes to, a `mark <template> downgrade` per template moved to an older version, the
/// `clash` records, then per file a `change` record (its change may also be `drop` or `keep`), a
/// `conflict <path>` when the update leaves the file conflicted, a `mark` per reason a created,
/// modified or restored file can run code, and a `warning` per handler warning.
pub fn update_plan(plan: &UpdatePlan, template: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![plan_record(
        template,
        plan.id(),
        plan.code_running_changes(),
    )];
    lines.extend(downgrade_marks(plan));
    lines.extend(plan_clashes(plan.clashes()));
    lines.extend(update_files(plan));
    lines
}

/// `mark <template> downgrade`: the template is the first field, where a file's mark has its path.
fn downgrade_marks(plan: &UpdatePlan) -> impl Iterator<Item = String> + '_ {
    let marked = plan.downgrades().iter();
    marked.map(|downgrade| record("mark", &[&downgrade.template, downgrade.name()]))
}

/// The update's records after its `plan` record, file by file; applying a draft prints them too.
pub(super) fn update_files(plan: &UpdatePlan) -> Vec<String> {
    plan.files().iter().flat_map(updated_records).collect()
}

fn updated_records(file: &UpdatedFile) -> Vec<String> {
    facts_records(&FileFacts {
        path: &file.path,
        change: file.change.name(),
        merge_type: file.merge_type,
        executable: file.executable,
        clears_executable: false,
        conflicted: file.conflicted,
        marks: update_marks(file),
        warnings: &file.warnings,
    })
}

/// The reasons an update's review marks: a created, modified or restored file's, as
/// `UpdatePlan::code_running_changes` counts.
pub fn update_marks(file: &UpdatedFile) -> &[CodeRisk] {
    match file.change {
        UpdateChange::Create | UpdateChange::Modify | UpdateChange::Drop => &file.risks,
        UpdateChange::Unchanged | UpdateChange::Skip | UpdateChange::Keep => &[],
    }
}

/// The records of an unapply's review: the `plan` record as an apply's, with the commit the
/// history records, then per file a `change` record (`restore`, `remove`, `unchanged` or
/// `keep`; the flag is the one the file is left with, `cleared` when the restore removes the
/// executable bit), a `mark` per reason a restored file can
/// run code, and `kept <path> <reason>` for a file left as it is.
pub fn unapply_plan(plan: &UnapplyPlan, template: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![plan_record(
        template,
        plan.id(),
        plan.code_running_changes(),
    )];
    lines.extend(plan.files().iter().flat_map(unapplied_records));
    lines
}

fn unapplied_records(file: &UnappliedFile) -> Vec<String> {
    let mut lines = facts_records(&FileFacts {
        path: &file.path,
        change: file.change.name(),
        merge_type: Some(file.merge_type),
        executable: file.executable,
        clears_executable: file.clears_executable(),
        conflicted: false,
        marks: unapply_marks(file),
        warnings: &[],
    });
    if let UnapplyChange::Keep(reason) = file.change {
        lines.push(record("kept", &[&file.path, reason.name()]));
    }
    lines
}

/// The reasons an unapply's review marks: a restored file's, as
/// `UnapplyPlan::code_running_changes` counts.
pub fn unapply_marks(file: &UnappliedFile) -> &[CodeRisk] {
    match file.change {
        UnapplyChange::Restore => &file.risks,
        UnapplyChange::Remove | UnapplyChange::Unchanged | UnapplyChange::Keep(_) => &[],
    }
}

#[cfg(test)]
mod tests;
