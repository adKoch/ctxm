//! The review people read before a template joins a project's templates (REQ-009 §2.1,
//! ADR-022 §2): the apply's, with the templates the whole holds after it, and the files left
//! conflicted (`CONFLICT`), as an update's review shows them. Every name from the template is
//! escaped.

use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

use super::review::{code_running_count, file_lines, heading, nothing_managed, written_line};
use crate::style::Style;

pub fn lines(plan: &UpdatePlan, applied: &AppliedTemplate, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(applied)), joined(plan, applied)];
    for file in plan.files() {
        lines.extend(file_lines(file, style));
    }
    if nothing_managed(plan.history(), applied) {
        lines.push(format!(
            "No file of {} will be managed; the template is still recorded in .ctxm/ctxm.lock.",
            escaped(&applied.name)
        ));
    }
    let left = conflicts(plan, "will be left with conflicts (marked CONFLICT)");
    lines.extend(left.map(|line| style.bold(&line)));
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `templates a, b, all at commit c2: each file is merged with the project's version`.
fn joined(plan: &UpdatePlan, applied: &AppliedTemplate) -> String {
    let names: Vec<String> = plan
        .history()
        .templates
        .iter()
        .map(|template| escaped(&template.name))
        .collect();
    format!(
        "templates {}, all at commit {}: each file is merged with the project's version",
        names.join(", "),
        escaped(&applied.commit)
    )
}

/// After the write: the apply's line, then the files left conflicted and how to resolve them.
// Repeats update/review.rs's resolve_hint: that module is private to update.rs (TSK-154 scope).
pub fn written(plan: &UpdatePlan, applied: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![written_line(plan.history(), applied)];
    if let Some(line) = conflicts(plan, "left with conflicts") {
        let them = if plan.conflicted_files() == 1 {
            "it"
        } else {
            "them"
        };
        lines.push(format!(
            "{line} Edit {them}, then run `ctxm resolve <file>`."
        ));
    }
    lines
}

/// `2 files will be left with conflicts (marked CONFLICT): a.md, b.md.`; `None` without any.
// Repeats update/review.rs's conflict_count: that module is private to update.rs (TSK-154 scope).
fn conflicts(plan: &UpdatePlan, phrase: &str) -> Option<String> {
    let names: Vec<String> = plan
        .files()
        .iter()
        .filter(|file| file.conflicted)
        .map(|file| escaped(&file.path))
        .collect();
    let files = match names.len() {
        0 => return None,
        1 => "1 file".to_string(),
        count => format!("{count} files"),
    };
    Some(format!("{files} {phrase}: {}.", names.join(", ")))
}
