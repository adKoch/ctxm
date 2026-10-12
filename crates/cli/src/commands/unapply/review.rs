//! The review people read before an unapply: the apply's (ADR-014 §3), with what is unapplied
//! in the heading, `restore`, `remove`, `unchanged` or `keep` per file, and why a file is kept.
//! After the write, what is left of the template and how to finish the kept files. Every name
//! from the history is escaped.

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::{AppliedTemplate, WritePlan};
use ctxm_core::library::escaped;
use ctxm_core::unapply::{KeptReason, UnappliedFile, UnapplyChange, UnapplyPlan};
use ctxm_core::MergeType;

use super::Request;
use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::commands::apply::session::ReviewedPlan;
use crate::porcelain::{unapply_change_name, unapply_marks, TemplateLeft};
use crate::style::Style;

impl ReviewedFile for UnappliedFile {
    fn path(&self) -> &str {
        &self.path
    }

    fn change_word(&self) -> &'static str {
        unapply_change_name(self.change)
    }

    fn shown_merge_type(&self) -> Option<MergeType> {
        Some(self.merge_type)
    }

    /// The flag the file is left with.
    fn executable(&self) -> bool {
        self.executable
    }

    fn clears_executable(&self) -> bool {
        UnappliedFile::clears_executable(self)
    }

    fn marks(&self) -> &[CodeRisk] {
        unapply_marks(self)
    }

    fn warnings(&self) -> &[Warning] {
        &[]
    }

    fn note(&self) -> Option<String> {
        let UnapplyChange::Keep(reason) = self.change else {
            return None;
        };
        Some(format!(
            "kept as it is: {reason}; {}",
            after_keeping(reason)
        ))
    }

    /// Restored and removed files have a diff; unchanged and kept ones none.
    fn diffed(&self) -> Option<Sides<'_>> {
        match self.change {
            UnapplyChange::Restore | UnapplyChange::Remove => Some(Sides {
                before: self.before.as_deref(),
                after: self.content.as_deref(),
            }),
            UnapplyChange::Unchanged | UnapplyChange::Keep(_) => None,
        }
    }
}

fn after_keeping(reason: KeptReason) -> &'static str {
    if is_held(reason) {
        "its original stays in .ctxm/"
    } else {
        "no longer managed"
    }
}

/// A file kept because its original could not be given back stays managed, original included
/// (`UnapplyChange::Keep`).
fn is_held(reason: KeptReason) -> bool {
    match reason {
        KeptReason::Conflict | KeptReason::Deleted => true,
        KeptReason::CreatedAndEdited => false,
    }
}

fn held(file: &UnappliedFile) -> bool {
    matches!(file.change, UnapplyChange::Keep(reason) if is_held(reason))
}

impl ReviewedPlan for UnapplyPlan {
    type File = UnappliedFile;

    fn id(&self) -> &str {
        UnapplyPlan::id(self)
    }

    fn files(&self) -> &[Self::File] {
        UnapplyPlan::files(self)
    }

    fn write_plan(&self) -> &WritePlan {
        UnapplyPlan::write_plan(self)
    }
}

/// `unapply template rust (commit c1, source local)`, or the file the request names.
pub(super) fn heading(request: &Request, template: &AppliedTemplate) -> String {
    let pin = format!(
        "commit {}, source {}",
        escaped(&template.commit),
        escaped(&template.source)
    );
    let name = escaped(&template.name);
    match request {
        Request::Template => format!("unapply template {name} ({pin})"),
        Request::File(path) => format!("unapply {} (template {name}, {pin})", escaped(path)),
        Request::TakeOriginal(path) => format!(
            "take the original of {}, discarding your edits to it (template {name}, {pin})",
            escaped(path)
        ),
    }
}

pub(super) fn lines(plan: &UnapplyPlan, heading: &str, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(heading)];
    for file in plan.files() {
        lines.extend(file_lines(file, style));
    }
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// What the history still holds of `template` after the plan is written.
pub(super) fn template_left(plan: &UnapplyPlan, template: &AppliedTemplate) -> TemplateLeft {
    let history = plan.history();
    let files = history.map_or(0, |history| {
        let of_template = history.files.iter();
        of_template
            .filter(|file| file.template == template.name)
            .count()
    });
    let applied = history.is_some_and(|history| {
        let mut listed = history.templates.iter();
        listed.any(|listed| listed.name == template.name)
    });
    TemplateLeft { files, applied }
}

/// After the write: what is left of the template, then the files kept with their original and
/// how to finish them.
pub(super) fn written(plan: &UnapplyPlan, template: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![what_is_left(plan, template)];
    let held_files = plan.files().iter().filter(|file| held(file));
    let held_paths: Vec<String> = held_files.map(|file| escaped(&file.path)).collect();
    if !held_paths.is_empty() {
        lines.push(held_line(&held_paths));
        lines.push(FINISH_HINT.to_string());
    }
    lines
}

fn what_is_left(plan: &UnapplyPlan, template: &AppliedTemplate) -> String {
    let name = escaped(&template.name);
    let left = template_left(plan, template);
    if plan.history().is_none() {
        return format!("Unapplied template {name}: nothing of ctxm is left in the project.");
    }
    if !left.applied {
        return format!("Unapplied template {name}: the project no longer uses it.");
    }
    let released = plan.files().iter().filter(|file| !held(file)).count();
    format!(
        "Unapplied {}; template {name} still manages {}.",
        files(released),
        files(left.files)
    )
}

fn held_line(paths: &[String]) -> String {
    format!(
        "{} kept with the original in .ctxm/: {}.",
        files(paths.len()),
        paths.join(", ")
    )
}

const FINISH_HINT: &str = "To finish: `ctxm diff --original <file>` shows the original; `ctxm \
    unapply --take-original <file>` takes it back as it was, or settle the file and run `ctxm \
    unapply <file>`.";

fn files(count: usize) -> String {
    match count {
        1 => "1 file".to_string(),
        count => format!("{count} files"),
    }
}

#[cfg(test)]
mod tests;
