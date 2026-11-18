//! The review people read before one template of several is taken out, and what is said after
//! the write: an update's review of the templates left (ADR-014 §3), each file only the
//! template wrote told in the unapply's words (`restore`, `remove`, `keep`). The core keeps no
//! reason for a kept file there (TSK-155), so the review only says it is kept and whether ctxm
//! still holds its original. Every name from the history is escaped.

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::{AppliedTemplate, History};
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::commands::unapply::review::{held_line, FINISH_HINT};
use crate::commands::update::review::{conflicts, templates_named};
use crate::style::Style;

/// The template taken out, with its pin, and the history before.
pub struct TakenOut<'a> {
    pub template: &'a AppliedTemplate,
    pub before: &'a History,
}

pub fn lines(plan: &UpdatePlan, taken_out: &TakenOut, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(taken_out))];
    for file in plan.files() {
        lines.extend(file_lines(&told(file, plan.history()), style));
    }
    lines.extend(conflicts::to_review(plan).map(|line| style.bold(&line)));
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `unapply template nix (commit c1, source local), keeping template game-code`.
fn heading(taken_out: &TakenOut) -> String {
    let template = taken_out.template;
    let others: Vec<AppliedTemplate> = taken_out
        .before
        .templates
        .iter()
        .filter(|other| other.name != template.name)
        .cloned()
        .collect();
    format!(
        "unapply template {} (commit {}, source {}), keeping {}",
        escaped(&template.name),
        escaped(&template.commit),
        escaped(&template.source),
        templates_named(&others)
    )
}

fn told<'a>(file: &'a UpdatedFile, after: &History) -> TakenOutFile<'a> {
    TakenOutFile {
        file,
        managed: after.file(&file.path).is_some(),
    }
}

/// A file of the plan, told as an unapply tells it.
struct TakenOutFile<'a> {
    file: &'a UpdatedFile,
    /// Whether the history after still manages it: a kept file then holds its original.
    managed: bool,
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
        if self.file.change != UpdateChange::Keep {
            return None;
        }
        let after = if self.managed {
            "its original stays in .ctxm/"
        } else {
            "no longer managed"
        };
        Some(format!("kept as it is; {after}"))
    }

    fn conflicted(&self) -> bool {
        self.file.conflicted
    }

    fn diffed(&self) -> Option<Sides<'_>> {
        self.file.diffed()
    }
}

/// After the write: what is left of the template and who manages the files, the files kept
/// with their original and how to finish them, then the conflicts and how to resolve them.
pub fn written(plan: &UpdatePlan, template: &AppliedTemplate) -> Vec<String> {
    let history = plan.history();
    let mut lines = vec![what_is_left(history, template)];
    let held = plan.files().iter().filter(|file| is_held(file, history));
    let held_paths: Vec<String> = held.map(|file| escaped(&file.path)).collect();
    if !held_paths.is_empty() {
        lines.push(held_line(&held_paths));
        lines.push(FINISH_HINT.to_string());
    }
    lines.extend(conflicts::to_resolve(plan));
    lines
}

fn what_is_left(history: &History, template: &AppliedTemplate) -> String {
    let name = escaped(&template.name);
    let managed = history.files.len();
    let files = if managed == 1 { "file" } else { "files" };
    let still_listed = history.templates.iter().any(|t| t.name == template.name);
    let state = if still_listed {
        "files of it kept with their original keep it listed"
    } else {
        "the project no longer uses it"
    };
    format!("Unapplied template {name}: {state}; {managed} managed {files} left.")
}

fn is_held(file: &UpdatedFile, after: &History) -> bool {
    file.change == UpdateChange::Keep && after.file(&file.path).is_some()
}

#[cfg(test)]
mod tests;
