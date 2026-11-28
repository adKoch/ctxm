//! The review people read before an apply (ADR-014 §3): the template and its pin, one line per
//! file (change, path, merge type, `EXECUTABLE`), a prominent mark under each change that can run
//! code, the handler's warnings, how many changes can run code, and the plan's identifier.
//! Every name from the template is escaped.

use ctxm_core::apply::{ApplyPlan, CodeRisk};
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;

use super::reviewed::ReviewedFile;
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
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

pub fn heading(applied: &AppliedTemplate) -> String {
    format!(
        "apply template {} (commit {}, source {})",
        named_at_pin(applied),
        escaped(applied.pin.commit()),
        escaped(&applied.source)
    )
}

/// `coding@2.1-b` for a template pinned to a version, the bare name for a commit pin: the commit
/// is named beside it, so a version never hides which library state is read.
pub fn named_at_pin(applied: &AppliedTemplate) -> String {
    match applied.pin.version() {
        Some(version) => format!("{}@{version}", escaped(&applied.name)),
        None => escaped(&applied.name),
    }
}

/// A file's line, then its marks, warnings and note, indented.
pub fn file_lines(file: &impl ReviewedFile, style: Style) -> Vec<String> {
    let mut lines = vec![summary(file)];
    lines.extend(code_mark(file.marks(), style));
    for warning in file.warnings() {
        lines.push(format!("{INDENT}warning: {}", warning.kind));
    }
    if let Some(note) = file.note() {
        lines.push(format!("{INDENT}{note}"));
    }
    lines
}

/// `create     CLAUDE.md (markdown-merge)`, `skip       notes.md (not managed)`,
/// `modify     CLAUDE.md (markdown-merge, CONFLICT)`.
fn summary(file: &impl ReviewedFile) -> String {
    let change = file.change_word();
    let path = escaped(file.path());
    let mut details = match file.shown_merge_type() {
        Some(merge_type) if file.executable() => format!("{merge_type}, EXECUTABLE"),
        Some(merge_type) if file.clears_executable() => {
            format!("{merge_type}, EXECUTABLE BIT REMOVED")
        }
        Some(merge_type) => merge_type.to_string(),
        None => "not managed".to_string(),
    };
    if file.conflicted() {
        details.push_str(", CONFLICT");
    }
    format!("{change:<10} {path} ({details})")
}

/// The prominent `!! CAN RUN CODE: <reasons>` line under a file, none when it cannot run code;
/// `template add` prints it under the added file too.
pub fn code_mark(risks: &[CodeRisk], style: Style) -> Option<String> {
    if risks.is_empty() {
        return None;
    }
    let reasons: Vec<String> = risks.iter().map(ToString::to_string).collect();
    let mark = format!("{INDENT}!! CAN RUN CODE: {}", reasons.join("; "));
    Some(style.red(&style.bold(&mark)))
}

/// Whether the history the apply saves holds no file of the template: the core decides what is
/// managed (a skipped target is left out), so the review asks the history, not the changes.
pub fn nothing_managed(history: &History, applied: &AppliedTemplate) -> bool {
    !history
        .files
        .iter()
        .any(|file| file.belongs_to(&applied.name))
}

/// How many changes can run code, painted when any can.
pub fn code_running_count(count: usize, style: Style) -> String {
    match count {
        0 => "No change can run code.".to_string(),
        1 => style.red(&style.bold("1 change can run code (marked !!).")),
        count => style.red(&style.bold(&format!("{count} changes can run code (marked !!)."))),
    }
}

/// After a dry run: how to write exactly this plan.
pub fn dry_run_hint(id: &str) -> String {
    format!(
        "Dry run: nothing was written. To write exactly this plan, run the same command with \
         `--yes {id}` instead of `--dry-run`."
    )
}

/// After the write: the template, its commit and how many files ctxm now manages.
pub fn written(plan: &ApplyPlan, applied: &AppliedTemplate) -> String {
    written_line(plan.history(), applied)
}

/// `Applied template a at commit c1: 2 managed files.`, from the history after the write.
pub fn written_line(history: &History, applied: &AppliedTemplate) -> String {
    let managed = history.files.len();
    let files = if managed == 1 { "file" } else { "files" };
    format!(
        "Applied template {} at commit {}: {managed} managed {files}.",
        named_at_pin(applied),
        escaped(applied.pin.commit())
    )
}

#[cfg(test)]
mod tests;
