//! The review people read before a template joins a project's templates (REQ-009 §2.1,
//! ADR-022 §2): the apply's, with the templates the whole holds after it, and the files left
//! conflicted (`CONFLICT`), as an update's review shows them. Every name from the template is
//! escaped.

use ctxm_core::history::{AppliedTemplate, History, TemplatePin};
use ctxm_core::library::escaped;
use ctxm_core::update::UpdatePlan;

use super::review::{code_running_count, file_lines, heading, nothing_managed, written_line};
use crate::commands::status::{has_own_layer, OWN};
use crate::commands::update::review::{conflicts, templates_named};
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
    joined_setup(plan.history(), applied.pin.commit())
}

/// The setup a whole is planned with and the pins it is read at: `templates a, b, then the project's
/// own, all at commit c2: each file is merged with the project's version`, or, when a template
/// is held at another pin, `templates a, b, each at its pin (a@2.0; b commit c1): ...`.
pub(super) fn joined_setup(history: &History, commit: &str) -> String {
    format!(
        "{}, {}: each file is merged with the project's version",
        setup_named(history),
        pins_told(&history.templates, commit)
    )
}

fn pins_told(templates: &[AppliedTemplate], commit: &str) -> String {
    let at_commit = |template: &AppliedTemplate| matches!(&template.pin, TemplatePin::Commit(pinned) if pinned == commit);
    if templates.iter().all(at_commit) {
        return format!("all at commit {}", escaped(commit));
    }
    let pins: Vec<String> = templates.iter().map(pin_told).collect();
    format!("each at its pin ({})", pins.join("; "))
}

/// `coding@2.1-b`, or `nix commit <c>` for a commit pin.
fn pin_told(template: &AppliedTemplate) -> String {
    match &template.pin {
        TemplatePin::Version { version, .. } => format!("{}@{version}", escaped(&template.name)),
        TemplatePin::Commit(commit) => {
            format!("{} commit {}", escaped(&template.name), escaped(commit))
        }
    }
}

/// `templates a, b` (or `template a`), with `, then the project's own` when its own layer writes a
/// file.
pub(super) fn setup_named(history: &History) -> String {
    let templates = templates_named(&history.templates);
    match has_own_layer(history.files.iter()) {
        true => format!("{templates}, then {OWN}"),
        false => templates,
    }
}

/// After the write: the apply's line, then the files left conflicted and how to resolve them.
pub fn written(plan: &UpdatePlan, applied: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![written_line(plan.history(), applied)];
    lines.extend(conflicts::to_resolve(plan));
    lines
}

#[cfg(test)]
mod tests;
