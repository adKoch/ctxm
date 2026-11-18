//! The plan of an apply: what happens to each target file, the history that records it, and the
//! write plan the caller runs once the user agrees (ADR-008, ADR-014 §3).

use std::collections::BTreeMap;

use crate::handler::Warning;
use crate::history::{
    compose_save, AppliedFile, AppliedTemplate, BaseCopy, History, ManagedFile, WritePlan,
};
use crate::merge_type::MergeType;

use super::attribution::{FileMarks, LineMark};
use super::code::{risks_of, CodeRisk};
use super::error::ApplyError;
use super::fragments::RenderedFragment;
use super::identity::{identify, PlanInputs};
use super::targets::Target;
use super::{ApplyRequest, ProjectAfter};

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
    let mut history = history_of(request, after.values, &targets);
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
    })
}

fn history_of(
    request: &ApplyRequest,
    values: BTreeMap<String, String>,
    targets: &[Target],
) -> History {
    let template = AppliedTemplate {
        name: request.template.to_string(),
        source: request.source.to_string(),
        commit: request.commit.to_string(),
    };
    let files = targets
        .iter()
        .filter_map(|target| managed_file(&[request.template.to_string()], target))
        .collect();
    History {
        templates: vec![template],
        values,
        files,
        folders: Vec::new(),
    }
    .sorted()
}

/// The history's record of `target`, which `templates` write; `None` for a skipped target.
pub(crate) fn managed_file(templates: &[String], target: &Target) -> Option<ManagedFile> {
    Some(ManagedFile {
        path: target.path.clone(),
        templates: templates.to_vec(),
        merge_type: target.merge_type?,
        executable: target.executable,
        has_base: target.before.is_some(),
        base_executable: target.before.as_ref().map(|file| file.executable),
        conflicted: false,
    })
}

fn applied_files(targets: &[Target]) -> Vec<AppliedFile> {
    let managed = targets.iter().filter(|target| target.merge_type.is_some());
    managed.map(applied_file).collect()
}

/// An apply's output has no local edits yet, so what goes on disk is the rendered copy too.
pub(crate) fn applied_file(target: &Target) -> AppliedFile {
    AppliedFile {
        path: target.path.clone(),
        merged: target.content.clone(),
        base: match &target.before {
            Some(file) => BaseCopy::Store(file.bytes.clone()),
            None => BaseCopy::None,
        },
        rendered: target.content.clone(),
    }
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
