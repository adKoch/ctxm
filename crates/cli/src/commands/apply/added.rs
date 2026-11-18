//! The review people read before a template joins a project's templates (REQ-009 §2.1,
//! ADR-022 §2): the apply's, with the templates the whole holds after it, and the files left
//! conflicted (`CONFLICT`), as an update's review shows them. Every name from the template is
//! escaped.

use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

use super::review::{code_running_count, file_lines, heading, nothing_managed, written_line};
use crate::commands::update::review::{conflicts, names};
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
    lines.extend(conflicts::to_review(plan).map(|line| style.bold(&line)));
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `templates a, b, all at commit c2: each file is merged with the project's version`.
fn joined(plan: &UpdatePlan, applied: &AppliedTemplate) -> String {
    format!(
        "templates {}, all at commit {}: each file is merged with the project's version",
        names(&plan.history().templates),
        escaped(&applied.commit)
    )
}

/// After the write: the apply's line, then the files left conflicted and how to resolve them.
pub fn written(plan: &UpdatePlan, applied: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![written_line(plan.history(), applied)];
    lines.extend(conflicts::to_resolve(plan));
    lines
}
