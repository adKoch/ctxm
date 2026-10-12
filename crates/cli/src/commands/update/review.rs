//! The review people read before an update: the apply's (ADR-014 §3), with the pin the template
//! moves from and to, the files the template dropped (`drop`, `keep`), and the files the update
//! leaves conflicted (`CONFLICT`). Every name from the template is escaped.

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::escaped;
use ctxm_core::update::{UpdateChange, UpdatePlan, UpdatedFile};
use ctxm_core::MergeType;

use crate::commands::apply::review::{code_running_count, file_lines};
use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::porcelain::{update_change_name, update_marks};
use crate::style::Style;

/// The pin the history records now and the one the update records.
pub struct Pins<'a> {
    pub previous: &'a AppliedTemplate,
    pub target: &'a AppliedTemplate,
}

impl ReviewedFile for UpdatedFile {
    fn path(&self) -> &str {
        &self.path
    }

    fn change_word(&self) -> &'static str {
        update_change_name(self.change)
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

    fn note(&self) -> Option<&'static str> {
        match self.change {
            UpdateChange::Drop if self.content.is_none() => {
                Some("no longer in the template: removed (ctxm created it)")
            }
            UpdateChange::Drop => {
                Some("no longer in the template: restored to how it was before ctxm")
            }
            UpdateChange::Keep => {
                Some("no longer in the template: kept as it is (edited or deleted here)")
            }
            _ => None,
        }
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

pub fn lines(plan: &UpdatePlan, pins: &Pins, style: Style) -> Vec<String> {
    let mut lines = vec![style.bold(&heading(pins))];
    for file in plan.files() {
        lines.extend(file_lines(file, style));
    }
    if let Some(conflicts) = conflict_count(plan, "will be left with conflicts (marked CONFLICT)") {
        lines.push(style.bold(&conflicts.line));
    }
    lines.push(code_running_count(plan.code_running_changes(), style));
    lines.push(format!("plan {}", plan.id()));
    lines
}

/// `update template rust (commit a1 -> b2, source local)`.
fn heading(pins: &Pins) -> String {
    format!(
        "update template {} (commit {} -> {}, source {})",
        escaped(&pins.target.name),
        escaped(&pins.previous.commit),
        escaped(&pins.target.commit),
        escaped(&pins.target.source)
    )
}

/// `2 files will be left with conflicts (marked CONFLICT): a.md, b.md.`; `None` without any.
fn conflict_count(plan: &UpdatePlan, phrase: &str) -> Option<Conflicts> {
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
    let line = format!("{files} {phrase}: {}.", names.join(", "));
    Some(Conflicts {
        line,
        one: names.len() == 1,
    })
}

/// The line naming the conflicted files, and whether it names only one.
struct Conflicts {
    line: String,
    one: bool,
}

/// Nothing new in the library for the template; conflicts not resolved yet are named.
pub fn up_to_date(plan: &UpdatePlan, target: &AppliedTemplate) -> Vec<String> {
    let mut lines = vec![format!(
        "Template {} is up to date at commit {}: nothing was written.",
        escaped(&target.name),
        escaped(&target.commit)
    )];
    lines.extend(conflict_count(plan, "with conflicts not resolved yet").map(resolve_hint));
    lines
}

/// After the write: the template, its new commit, how many files ctxm manages, the conflicts.
pub fn written(plan: &UpdatePlan, target: &AppliedTemplate) -> Vec<String> {
    let managed = plan.history().files.len();
    let files = if managed == 1 { "file" } else { "files" };
    let mut lines = vec![format!(
        "Updated template {} to commit {}: {managed} managed {files}.",
        escaped(&target.name),
        escaped(&target.commit)
    )];
    lines.extend(conflict_count(plan, "left with conflicts").map(resolve_hint));
    lines
}

fn resolve_hint(conflicts: Conflicts) -> String {
    let them = if conflicts.one { "it" } else { "them" };
    format!(
        "{} Edit {them}, then run `ctxm resolve <file>`.",
        conflicts.line
    )
}

#[cfg(test)]
mod tests;
