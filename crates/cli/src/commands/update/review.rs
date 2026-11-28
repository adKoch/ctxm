//! The review people read before an update: the apply's (ADR-014 §3), with the pin the template
//! moves from and to, the files the template dropped (`drop`, `keep`), and the files the update
//! leaves conflicted (`CONFLICT`). A project's templates move together (REQ-009 §2a.4), so the
//! review names them all. Every name from the template is escaped.

pub mod conflicts;
mod pin_lines;

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::porcelain::update_marks;
use crate::style::Style;

/// The project's templates (never none) with the pin the history records now, and with the one
/// the update records. They share one pin (ADR-022 §2), so the first one's is shown.
pub struct Pins<'a> {
    pub previous: &'a [AppliedTemplate],
    pub target: &'a [AppliedTemplate],
}

/// What the review shows: the pins of the templates the update names (the heading), and the
/// project's templates before it, whose moves get a line each.
pub struct Review<'a> {
    pub pins: Pins<'a>,
    pub before: &'a [AppliedTemplate],
}

impl ReviewedFile for UpdatedFile {
    fn path(&self) -> &str {
        &self.path
    }

    fn change_word(&self) -> &'static str {
        self.change.name()
    }

    fn shown_merge_type(&self) -> Option<MergeType> {
        self.merge_type
            .filter(|_| self.change != UpdateChange::Skip)
    }

    fn executable(&self) -> bool {
        self.executable
    }

    fn marks(&self) -> &[CodeRisk] {
        update_marks(self)
    }

    fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    fn note(&self) -> Option<String> {
        let note = match self.change {
            UpdateChange::Drop if self.content.is_none() => {
                "no longer in the template: removed (ctxm created it)"
            }
            UpdateChange::Drop => "no longer in the template: restored to how it was before ctxm",
            UpdateChange::Keep => {
                "no longer in the template: kept as it is (edited or deleted here)"
            }
            _ => return None,
        };
        Some(note.to_string())
    }

    fn conflicted(&self) -> bool {
        self.conflicted
    }

    /// Files the update writes or removes have a diff; kept, unchanged and skipped ones none.
    fn diffed(&self) -> Option<Sides<'_>> {
        match self.change {
            UpdateChange::Create | UpdateChange::Modify | UpdateChange::Drop => Some(Sides {
                before: self.before.as_deref(),
                after: self.content.as_deref(),
            }),
            UpdateChange::Unchanged | UpdateChange::Skip | UpdateChange::Keep => None,
        }
    }
}

pub fn lines(plan: &UpdatePlan, review: &Review, style: Style) -> Vec<String> {
    let pins = &review.pins;
    let mut lines = vec![style.bold(&heading(pins))];
    let tells = [&pins.previous[0].pin, &pins.target[0].pin];
    lines.extend(pin_lines::lines(review.before, plan, tells, style));
    for file in plan.files() {
        lines.extend(file_lines(file, style));
    }
    lines.extend(conflicts::to_review(plan).map(|line| style.bold(&line)));
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `update template rust (commit a1 -> b2, source local)`, `update templates a, b (...)`.
fn heading(pins: &Pins) -> String {
    let (previous, target) = (&pins.previous[0], &pins.target[0]);
    format!(
        "update {} (commit {} -> {}, source {})",
        templates_named(pins.target),
        escaped(previous.pin.commit()),
        escaped(target.pin.commit()),
        escaped(&target.source)
    )
}

/// `template rust`, or `templates a, b` in the project's order.
pub fn templates_named(templates: &[AppliedTemplate]) -> String {
    match templates {
        [one] => format!("template {}", escaped(&one.name)),
        several => format!("templates {}", names(several)),
    }
}

/// `a, b`: the templates' names in the project's order.
pub fn names(templates: &[AppliedTemplate]) -> String {
    let names: Vec<String> = templates.iter().map(|t| escaped(&t.name)).collect();
    names.join(", ")
}

/// Nothing new in the library for the templates; conflicts not resolved yet are named.
pub fn up_to_date(plan: &UpdatePlan, target: &[AppliedTemplate]) -> Vec<String> {
    let named = match target {
        [one] => format!("Template {} is", escaped(&one.name)),
        several => format!("Templates {} are", names(several)),
    };
    let mut lines = vec![format!(
        "{named} up to date at commit {}: nothing was written.",
        escaped(target[0].pin.commit())
    )];
    lines.extend(conflicts::not_resolved_yet(plan));
    lines
}

/// After the write: the templates, their new commit, how many files ctxm manages, the conflicts.
pub fn written(plan: &UpdatePlan, target: &[AppliedTemplate]) -> Vec<String> {
    let managed = plan.history().files.len();
    let files = if managed == 1 { "file" } else { "files" };
    let mut lines = vec![format!(
        "Updated {} to commit {}: {managed} managed {files}.",
        templates_named(target),
        escaped(target[0].pin.commit())
    )];
    lines.extend(conflicts::to_resolve(plan));
    lines
}

#[cfg(test)]
mod tests;
