//! Previewing a draft (REQ-009 §2.4–2.6, §2a.2; ADR-022 §4–5): every file the draft would write,
//! planned with the steps every plan takes (`update::plan_drafted`) at the library's current
//! commit, with each line's mark and the file's difference to the file on disk. Pure: the library
//! and the project are only read.

use std::fmt;

use crate::apply::{ApplyError, LineMark};
use crate::history::{load_history, ProjectFiles};
use crate::library::LibraryStore;
use crate::rendering::ProjectBuiltins;
use crate::status::ChangeSides;
use crate::update::{plan_drafted, Decided, Drafted, UpdateError, UpdateRequest, UpdatedFile};

use super::error::DraftError;
use super::model::Draft;

/// The library a draft is previewed at: the store's source and commit, which may be later than
/// the draft's.
#[derive(Debug, Clone, Copy)]
pub struct PreviewRequest<'a> {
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
    /// The targets in the whole's order, then the managed files no template writes any more.
    pub files: Vec<PreviewFile>,
}

impl DraftPreview {
    /// The library changed since the draft was made: the preview is planned at the current
    /// commit and says so (REQ-009 §2a.2).
    pub fn library_changed(&self) -> bool {
        self.draft_commit != self.commit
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
}

impl PreviewFile {
    fn of(decided: Decided) -> Self {
        Self {
            file: decided.update.review.file,
            marks: decided.marks,
        }
    }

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

/// The preview of `draft` on the project, planned at `request`'s commit, or the one reason it
/// cannot be planned. Nothing is written.
pub fn preview_draft(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    draft: &Draft,
    request: &PreviewRequest,
) -> Result<DraftPreview, PreviewError> {
    draft.validate().map_err(PreviewError::Draft)?;
    let files = plan_files(library, project, draft, request).map_err(PreviewError::Plan)?;
    Ok(DraftPreview {
        draft_commit: draft.commit.clone(),
        commit: request.commit.to_string(),
        files: files.into_iter().map(PreviewFile::of).collect(),
    })
}

/// The draft's templates and own layer as one whole onto the project's history, the draft's
/// values winning over the history's as a request's do (ADR-007).
fn plan_files(
    library: &dyn LibraryStore,
    project: &dyn ProjectFiles,
    draft: &Draft,
    request: &PreviewRequest,
) -> Result<Vec<Decided>, ApplyError> {
    let drafted = Drafted {
        before: load_history(project)?.unwrap_or_default(),
        templates: draft.templates.clone(),
        own: &draft.own,
        request: UpdateRequest {
            template: "",
            source: request.source,
            commit: request.commit,
            values: &draft.values,
            project: request.project,
        },
    };
    plan_drafted(library, project, drafted).map_err(planning_error)
}

/// A draft's plan looks up no applied template, so only a failure of the plan itself comes back.
fn planning_error(error: UpdateError) -> ApplyError {
    match error {
        UpdateError::Plan(error) => error,
        UpdateError::NotApplied(template) => {
            unreachable!("no applied template `{template}` is looked up")
        }
    }
}

/// Why a draft cannot be previewed.
#[derive(Debug, PartialEq, Eq)]
pub enum PreviewError {
    /// The draft breaks a rule a stored one is held to.
    Draft(DraftError),
    /// Reading the library or the project, rendering or combining failed as in an apply.
    Plan(ApplyError),
}

impl fmt::Display for PreviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft(error) => error.fmt(formatter),
            Self::Plan(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for PreviewError {}
