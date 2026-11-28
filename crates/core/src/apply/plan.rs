//! The plan of an apply: what happens to each target file, the history that records it, and the
//! write plan the caller runs once the user agrees (ADR-008, ADR-014 §3).

mod records;

pub(crate) use records::{applied_file, managed_file};

use crate::handler::Warning;
use crate::history::{compose_save, History, WritePlan};
use crate::library::PlanClashes;
use crate::merge_type::MergeType;

use super::attribution::{FileMarks, LineMark};
use super::code::{risks_of, CodeRisk};
use super::error::ApplyError;
use super::fragments::RenderedFragment;
use super::identity::{identify, PlanInputs};
use super::targets::Target;
use super::{ApplyRequest, ProjectAfter};
use records::{applied_files, history_of};

/// What the apply does to one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Create,
    /// New content or a new executable flag.
    Modify,
    /// Managed from now on, the content and flag as they are.
    Unchanged,
    /// Every fragment was skipped (see the warnings): the file is left alone and not managed.
    Skip,
}

/// One target file of the plan.
#[derive(Debug, PartialEq, Eq)]
pub struct PlannedFile {
    pub path: String,
    pub change: ChangeKind,
    /// The merge type the history records; `None` only for a skipped file.
    pub merge_type: Option<MergeType>,
    /// The file before the apply, the base the history stores; `None` when the apply creates it.
    pub before: Option<Vec<u8>>,
    /// The file after the apply.
    pub content: Vec<u8>,
    pub executable: bool,
    /// Why the file can run code; empty when it cannot.
    pub risks: Vec<CodeRisk>,
    pub warnings: Vec<Warning>,
}

#[derive(Debug)]
pub struct ApplyPlan {
    id: String,
    files: Vec<PlannedFile>,
    marks: Vec<FileMarks>,
    history: History,
    write_plan: WritePlan,
    clashes: PlanClashes,
}

impl ApplyPlan {
    /// Hex SHA-256 of every input and output of the plan: the same library commit, project files
    /// and values give the same identifier, any other byte gives another (ADR-014: `--yes` runs
    /// only the plan a `--dry-run` showed).
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The target files in template order.
    pub fn files(&self) -> &[PlannedFile] {
        &self.files
    }

    /// The history after the apply.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Managed files, stored copies and the lock, for `ProjectFiles::write_all`.
    pub fn write_plan(&self) -> &WritePlan {
        &self.write_plan
    }

    /// The clashes of the templates the plan reads, or why they could not be read: a warning
    /// beside the plan, which its identifier does not cover (its inputs are the same).
    pub fn clashes(&self) -> &PlanClashes {
        &self.clashes
    }

    /// Where each line of the file at `path` comes from, one mark per line of its planned
    /// content (REQ-009 §2.4); `None` for a path the plan does not touch.
    pub fn marks(&self, path: &str) -> Option<&[LineMark]> {
        let file = self.marks.iter().find(|file| file.path == path)?;
        Some(&file.lines)
    }

    /// Every handler warning, file by file (skipped fragments, unreadable inputs).
    pub fn warnings(&self) -> impl Iterator<Item = &Warning> {
        self.files.iter().flat_map(|file| &file.warnings)
    }

    /// How many created or modified files can run code (ADR-014: the review says it).
    pub fn code_running_changes(&self) -> usize {
        let changes = [ChangeKind::Create, ChangeKind::Modify];
        self.files
            .iter()
            .filter(|file| changes.contains(&file.change) && !file.risks.is_empty())
            .count()
    }
}

/// The plan for `after`; refused when the history or the write plan refuses the result.
pub(super) fn compose(
    request: &ApplyRequest,
    fragments: &[RenderedFragment],
    after: ProjectAfter,
) -> Result<ApplyPlan, ApplyError> {
    let targets = after.targets;
    let mut history = history_of(after.template, after.values, &targets);
    history.folders = after.folders;
    let write_plan = compose_save(&history, &applied_files(&targets))?;
    let inputs = PlanInputs {
        request,
        values: &history.values,
        fragments,
        targets: &targets,
        write_plan: &write_plan,
    };
    let id = identify(&inputs);
    let marks = targets.iter().map(FileMarks::of).collect();
    let files = targets.into_iter().map(planned_file).collect();
    Ok(ApplyPlan {
        id,
        files,
        marks,
        history,
        write_plan,
        clashes: after.clashes,
    })
}

pub(crate) fn planned_file(target: Target) -> PlannedFile {
    PlannedFile {
        change: change_of(&target),
        risks: risks_of(&target.path, &target.content, target.executable),
        merge_type: target.merge_type,
        before: target.before.map(|file| file.bytes),
        path: target.path,
        content: target.content,
        executable: target.executable,
        warnings: target.warnings,
    }
}

fn change_of(target: &Target) -> ChangeKind {
    let Some(before) = &target.before else {
        return ChangeKind::Create;
    };
    if target.merge_type.is_none() {
        return ChangeKind::Skip;
    }
    let same = before.bytes == target.content && before.executable == target.executable;
    if same {
        ChangeKind::Unchanged
    } else {
        ChangeKind::Modify
    }
}
