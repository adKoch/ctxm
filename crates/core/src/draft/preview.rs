//! Previewing a draft (REQ-009 §2.4–2.6, §2a.2; ADR-022 §4–5): every file applying the draft
//! would write, from the very plan an apply runs (`plan_draft`), with each line's mark and the
//! file's difference to the file on disk. Pure: the library and the project are only read.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::apply::{ApplyError, LineMark};
use crate::history::ProjectFiles;
use crate::library::{Library, PlanClashes};
use crate::rendering::ProjectBuiltins;
use crate::status::ChangeSides;
use crate::update::{UpdatePlan, UpdatedFile};

use super::apply::plan_draft;
use super::error::DraftError;
use super::model::Draft;

/// The draft to preview or apply and the library it is planned at: the store's source and
/// commit, which may be later than the draft's.
#[derive(Debug, Clone, Copy)]
pub struct PreviewRequest<'a> {
    pub draft: &'a Draft,
    pub source: &'a str,
    pub commit: &'a str,
    pub project: &'a ProjectBuiltins,
}

/// What applying the draft would do, file by file.
#[derive(Debug)]
pub struct DraftPreview {
    /// The commit the draft was made at.
    pub draft_commit: String,
    /// The commit it was planned at.
    pub commit: String,
    /// The templates the draft holds no pin for, planned at a later commit than the draft's: the
    /// library changed for them (REQ-010 D8).
    pub changed_templates: Vec<String>,
    /// The identifier of the plan applying the draft would run (`DraftPlan`, ADR-014): it
    /// differs once the library or the project moved.
    pub id: String,
    /// The targets in the whole's order, then the managed files no template writes any more.
    pub files: Vec<PreviewFile>,
    /// The clashes of the templates the plan reads, or why they could not be read; the plan's
    /// own, so applying the draft warns of the same.
    pub clashes: PlanClashes,
}

impl DraftPreview {
    /// The library changed since the draft was made, for a template it follows: the preview is
    /// planned at the current commit and says so (REQ-009 §2a.2).
    pub fn library_changed(&self) -> bool {
        !self.changed_templates.is_empty()
    }

    pub fn file(&self, path: &str) -> Option<&PreviewFile> {
        self.files.iter().find(|preview| preview.file.path == path)
    }
}

/// One file of the preview: its change as an update reports it, with the file on disk as
/// `before` and the result as `content`.
#[derive(Debug, PartialEq, Eq)]
pub struct PreviewFile {
    pub file: UpdatedFile,
    /// Where each line of `file.content` comes from; empty when the file is absent after.
    pub marks: Vec<LineMark>,
    /// The lock names the file after the apply. A kept file (`UpdateChange::Keep`) of a
    /// template or own fragment the draft drops is not (TSK-171); one a kept template stopped
    /// writing stays managed when it has a stored original (`dropped-files.md`).
    pub managed: bool,
}

impl PreviewFile {
    /// The difference to the file on disk, as every review shows a change (`ChangeSides`).
    pub fn diff(&self) -> Vec<String> {
        let sides = ChangeSides {
            path: &self.file.path,
            before: self.file.before.as_deref(),
            after: self.file.content.as_deref(),
        };
        sides.diff()
    }
}

/// The preview of `request.draft` on the project, planned at `request`'s commit, or the one
/// reason it cannot be planned. Nothing is written.
pub fn preview_draft(
    library: Library<'_>,
    project: &dyn ProjectFiles,
    request: &PreviewRequest,
) -> Result<DraftPreview, PreviewError> {
    let planned = plan_draft(library, project, request)?;
    let (draft_commit, commit) = (planned.draft_commit.clone(), planned.commit.clone());
    let changed_templates = planned.changed_templates.clone();
    let (plan, marks) = planned.into_parts();
    let id = plan.id().to_string();
    let clashes = plan.clashes().clone();
    Ok(DraftPreview {
        draft_commit,
        commit,
        changed_templates,
        id,
        files: preview_files(plan, marks),
        clashes,
    })
}

/// Each planned file with its marks, and whether the history after the plan still manages it.
fn preview_files(plan: UpdatePlan, mut marks: BTreeMap<String, Vec<LineMark>>) -> Vec<PreviewFile> {
    let managed: BTreeSet<String> = plan
        .history()
        .files
        .iter()
        .map(|file| file.path.clone())
        .collect();
    let files = plan.into_files().into_iter().map(|file| PreviewFile {
        marks: marks.remove(&file.path).unwrap_or_default(),
        managed: managed.contains(&file.path),
        file,
    });
    files.collect()
}

/// Why a draft cannot be previewed or applied.
#[derive(Debug, PartialEq, Eq)]
pub enum PreviewError {
    /// The draft breaks a rule a stored one is held to.
    Draft(DraftError),
    /// The draft lists no template: a project with only its own layer is not managed by ctxm
    /// (TSK-167 review), so such a draft is never previewed or applied.
    NoTemplate,
    /// Reading the library or the project, rendering, combining or recording failed as in an
    /// apply.
    Plan(ApplyError),
}

impl fmt::Display for PreviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft(error) => error.fmt(formatter),
            Self::NoTemplate => write!(formatter, "a draft needs at least one template"),
            Self::Plan(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for PreviewError {}
