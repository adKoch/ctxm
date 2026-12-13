//! The review people read before an update: the apply's (ADR-014 §3), with the pins the moved
//! templates go from and to, the files the template dropped (`drop`, `keep`), and the files the
//! update leaves conflicted (`CONFLICT`). The review names the templates the update moves: every
//! one of the project, or the one named (REQ-009 §2a.4, REQ-010 A1.3). Every name from the
//! template is escaped.

pub mod conflicts;
mod pin_lines;

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::{AppliedTemplate, WritePlan};
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::commands::apply::session::ReviewedPlan;
use crate::commands::clashes;
use crate::commands::confirmation::Identified;
use crate::porcelain::update_marks;
use crate::style::Style;

/// The templates the update moves (never none) with the pin the history records now, and with
/// the one the update records. The heading shows the first one's commits; a move it cannot tell
/// gets a pin line of its own (`pin_lines`).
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

impl Identified for UpdatePlan {
    fn id(&self) -> &str {
        UpdatePlan::id(self)
    }
}

impl ReviewedPlan for UpdatePlan {
    type File = UpdatedFile;

    fn files(&self) -> &[Self::File] {
        UpdatePlan::files(self)
    }

    fn write_plan(&self) -> &WritePlan {
        UpdatePlan::write_plan(self)
    }
}

pub fn lines(plan: &UpdatePlan, review: &Review, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(&review.pins))];
    lines.extend(pin_lines::lines(review, plan, style));
    lines.extend(clashes::lines(plan.clashes()));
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
    let previous = pins
        .previous
        .first()
        .expect("an update moves only a template the project had");
    let target = pins
        .target
        .first()
        .expect("the core plans only a template the project has");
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
        [one] => format!("template {}", escaped(&one.label())),
        several => format!("templates {}", names(several)),
    }
}

/// `a, b`: the template instances' canonical labels in the project's order.
pub fn names(templates: &[AppliedTemplate]) -> String {
    let names: Vec<String> = templates.iter().map(|t| escaped(&t.label())).collect();
    names.join(", ")
}

/// Nothing new in the library for the templates; conflicts not resolved yet are named.
pub fn up_to_date(plan: &UpdatePlan, target: &[AppliedTemplate]) -> Vec<String> {
    let named = match target {
        [one] => format!("Template {} is", escaped(&one.label())),
        several => format!("Templates {} are", names(several)),
    };
    let first = target
        .first()
        .expect("the core plans only a template the project has");
    let mut lines = vec![format!(
        "{named} up to date at commit {}: nothing was written.",
        escaped(first.pin.commit())
    )];
    lines.extend(clashes::lines(plan.clashes()));
    lines.extend(conflicts::not_resolved_yet(plan));
    lines
}

/// After the write: the templates, their new commit, how many files ctxm manages, the conflicts.
pub fn written(plan: &UpdatePlan, target: &[AppliedTemplate]) -> Vec<String> {
    let managed = plan.history().files.len();
    let files = if managed == 1 { "file" } else { "files" };
    let first = target
        .first()
        .expect("the core plans only a template the project has");
    let mut lines = vec![format!(
        "Updated {} to commit {}: {managed} managed {files}.",
        templates_named(target),
        escaped(first.pin.commit())
    )];
    lines.extend(conflicts::to_resolve(plan));
    lines
}

#[cfg(test)]
mod tests;
