//! The review people read before an apply (ADR-014 §3): the template and its pin, one line per
//! file (change, path, merge type, `EXECUTABLE`), a prominent mark under each change that can run
//! code, the handler's warnings, how many changes can run code, and the plan's identifier.
//! Every name from the template is escaped.

use ctxm_core::apply::{ApplyPlan, ChangeKind, PlannedFile};
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;

use crate::porcelain::{change_name, marks};
use crate::style::Style;

/// Where the details under a file line start: after the widest change name and a space.
const INDENT: &str = "           ";

pub fn lines(plan: &ApplyPlan, applied: &AppliedTemplate, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(applied))];
    for file in plan.files() {
        lines.extend(file_lines(file, style));
    }
    if nothing_managed(plan.history(), applied) {
        lines.push(
            "No file will be managed; the template is still recorded in .ctxm/ctxm.lock."
                .to_string(),
        );
    }
    lines.push(code_running_count(plan, style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

fn heading(applied: &AppliedTemplate) -> String {
    format!(
        "apply template {} (commit {}, source {})",
        escaped(&applied.name),
        escaped(&applied.commit),
        escaped(&applied.source)
    )
}

fn file_lines(file: &PlannedFile, style: Style) -> Vec<String> {
    let mut lines = vec![summary(file)];
    let reasons: Vec<String> = marks(file).iter().map(ToString::to_string).collect();
    if !reasons.is_empty() {
        let mark = format!("{INDENT}!! CAN RUN CODE: {}", reasons.join("; "));
        lines.push(style.red(&style.bold(&mark)));
    }
    for warning in &file.warnings {
        lines.push(format!("{INDENT}warning: {}", warning.kind));
    }
    lines
}

/// `create     CLAUDE.md (markdown-merge)`, `skip       notes.md (not managed)`.
fn summary(file: &PlannedFile) -> String {
    let change = change_name(file.change);
    let path = escaped(&file.path);
    let details = match file.merge_type {
        Some(_) if file.change == ChangeKind::Skip => "not managed".to_string(),
        Some(merge_type) if file.executable => format!("{merge_type}, EXECUTABLE"),
        Some(merge_type) => merge_type.to_string(),
        None => "not managed".to_string(),
    };
    format!("{change:<10} {path} ({details})")
}

/// Whether the history the apply saves holds no file of the template: the core decides what is
/// managed (a skipped target is left out), so the review asks the history, not the changes.
fn nothing_managed(history: &History, applied: &AppliedTemplate) -> bool {
    !history
        .files
        .iter()
        .any(|file| file.template == applied.name)
}

fn code_running_count(plan: &ApplyPlan, style: Style) -> String {
    match plan.code_running_changes() {
        0 => "No change can run code.".to_string(),
        1 => style.red(&style.bold("1 change can run code (marked !!).")),
        count => style.red(&style.bold(&format!("{count} changes can run code (marked !!)."))),
    }
}

/// After a dry run: how to write exactly this plan.
pub fn dry_run_hint(plan: &ApplyPlan) -> String {
    format!(
        "Dry run: nothing was written. To write exactly this plan, run the same command with \
         `--yes {}` instead of `--dry-run`.",
        plan.id()
    )
}

/// After the write: the template, its commit and how many files ctxm now manages.
pub fn written(plan: &ApplyPlan, applied: &AppliedTemplate) -> String {
    let managed = plan.history().files.len();
    let files = if managed == 1 { "file" } else { "files" };
    format!(
        "Applied template {} at commit {}: {managed} managed {files}.",
        escaped(&applied.name),
        escaped(&applied.commit)
    )
}

#[cfg(test)]
mod tests;
