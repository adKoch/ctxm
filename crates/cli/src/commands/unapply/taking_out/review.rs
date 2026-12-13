//! The review people read before one template of several is taken out, and what is said after
//! the write: an update's review of the templates left (ADR-014 §3), each file only the
//! template wrote told in the unapply's words (`restore`, `remove`, `keep`). The core keeps no
//! reason for a kept file there (TSK-155): a kept file the history after the plan no longer
//! names is said to be no longer managed, one a template left holds gets the update's note.
//! Every name from the history is escaped.

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::commands::clashes;
use crate::commands::update::review::{conflicts, templates_named};
use crate::porcelain::{kept_unmanaged_after, KEPT_UNMANAGED};
use crate::style::Style;

/// The template taken out, with its pin, and the history before.
pub struct TakenOut<'a> {
    pub template: &'a AppliedTemplate,
    pub before: &'a History,
}

pub fn lines(plan: &UpdatePlan, taken_out: &TakenOut, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(taken_out))];
    lines.extend(clashes::lines(plan.clashes()));
    let after = plan.history();
    for file in plan.files() {
        lines.extend(file_lines(&TakenOutFile { file, after }, style));
    }
    lines.extend(conflicts::to_review(plan).map(|line| style.bold(&line)));
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `unapply template nix (commit c1, source local), keeping template game-code`.
fn heading(taken_out: &TakenOut) -> String {
    let template = taken_out.template;
    let target = template.instance();
    let others: Vec<AppliedTemplate> = taken_out
        .before
        .templates
        .iter()
        .filter(|other| !other.matches_instance(&target))
        .cloned()
        .collect();
    format!(
        "unapply template {} (commit {}, source {}), keeping {}",
        escaped(&template.label()),
        escaped(template.pin.commit()),
        escaped(&template.source),
        templates_named(&others)
    )
}

/// A file of the plan, told as an unapply tells it, and the history after the plan, which
/// tells whether it stays managed.
struct TakenOutFile<'a> {
    file: &'a UpdatedFile,
    after: &'a History,
}

impl ReviewedFile for TakenOutFile<'_> {
    fn path(&self) -> &str {
        &self.file.path
    }

    /// A file given back is an update's `drop`: `remove` when ctxm created it, else `restore`.
    fn change_word(&self) -> &'static str {
        match self.file.change {
            UpdateChange::Drop if self.file.content.is_none() => "remove",
            UpdateChange::Drop => "restore",
            _ => self.file.change_word(),
        }
    }

    fn shown_merge_type(&self) -> Option<MergeType> {
        self.file.shown_merge_type()
    }

    fn executable(&self) -> bool {
        self.file.executable
    }

    fn marks(&self) -> &[CodeRisk] {
        self.file.marks()
    }

    fn warnings(&self) -> &[Warning] {
        &self.file.warnings
    }

    fn note(&self) -> Option<String> {
        match kept_unmanaged_after(self.file, self.after) {
            true => Some(KEPT_UNMANAGED.to_string()),
            // Only a held file takes update's note: a dropped one is told `restore` or `remove`,
            // and update's note for it ("no longer in the template") would repeat that badly.
            false if self.file.change == UpdateChange::Keep => self.file.note(),
            false => None,
        }
    }

    fn conflicted(&self) -> bool {
        self.file.conflicted
    }

    fn diffed(&self) -> Option<Sides<'_>> {
        self.file.diffed()
    }
}

/// After the write: that the template left and how many files ctxm still manages, then the
/// conflicts and how to resolve them.
pub fn written(plan: &UpdatePlan, template: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![what_is_left(plan.history(), template)];
    lines.extend(conflicts::to_resolve(plan));
    lines
}

fn what_is_left(history: &History, template: &AppliedTemplate) -> String {
    let name = escaped(&template.label());
    let managed = history.files.len();
    let files = if managed == 1 { "file" } else { "files" };
    format!(
        "Unapplied template {name}: the project no longer uses it; {managed} managed {files} left."
    )
}

#[cfg(test)]
mod tests;
