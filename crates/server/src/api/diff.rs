//! `getLocalDiff`: local edits from what ctxm wrote to the disk (`status::compare`,
//! `status::local_diff`), the lines `ctxm diff` prints. A file that cannot be read is listed in
//! `unreadable` and gives exit meaning `error`, as `ctxm diff` fails after the other diffs.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::history::{History, ManagedFile};
use ctxm_core::library::escaped;
use ctxm_core::status::{compare, local_diff, Comparison, Current, FileState};
use serde::{Deserialize, Serialize};

use super::error::CliExit;
use super::project::Project;
use super::request::Params;
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::denylist::is_denied;
use crate::state::AppState;

/// `?project=[&file=]`: all managed files, or only `file` (raw, as the lock lists it).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFiles {
    pub project: String,
    pub file: Option<String>,
}

#[derive(Serialize)]
struct LocalDiff {
    project: Label,
    files: Vec<FileDiff>,
    unreadable: Vec<UnreadableFile>,
    cli: CliExit,
}

#[derive(Serialize)]
struct FileDiff {
    path: Label,
    state: &'static str,
    withheld: bool,
    lines: Vec<String>,
}

#[derive(Serialize)]
struct UnreadableFile {
    path: Label,
    reason: String,
}

pub async fn get_local_diff(
    State(state): State<AppState>,
    Params(query): Params<ProjectFiles>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        let history = project.history()?;
        let selected = selected(&history, query.file.as_deref())?;
        let compared = selected
            .into_iter()
            .map(|managed| compare(&project.files, managed).map(|found| (managed, found)))
            .collect::<Result<Vec<_>, _>>()
            .map_err(refusal::history)?;
        ok(local(&project, &compared))
    })
    .await
}

/// Every managed file, or the one named; a path the lock does not list is `not-listed`.
pub fn selected<'a>(
    history: &'a History,
    file: Option<&str>,
) -> Result<Vec<&'a ManagedFile>, ApiError> {
    let Some(path) = file else {
        return Ok(history.files.iter().collect());
    };
    match history.file(path) {
        Some(managed) => Ok(vec![managed]),
        None => Err(refusal::not_listed(format!(
            "`{}` is not a file ctxm manages in this project",
            escaped(path)
        ))),
    }
}

fn local(project: &Project, compared: &[(&ManagedFile, Comparison)]) -> LocalDiff {
    let changed = compared.iter().filter(|(_, found)| is_changed(found));
    let unreadable: Vec<_> = compared.iter().filter_map(unreadable_file).collect();
    LocalDiff {
        project: Label::of(&project.path),
        files: changed
            .map(|(managed, found)| file_diff(managed, found))
            .collect(),
        cli: if unreadable.is_empty() {
            CliExit::SUCCESS
        } else {
            CliExit::ERROR
        },
        unreadable,
    }
}

/// A file with lines to show: modified or missing (unreadable ones are listed apart).
fn is_changed(found: &Comparison) -> bool {
    matches!(found.state(), FileState::Modified | FileState::Missing)
}

/// A conflicted file is `conflicted`, as `ctxm status` names it; a denylisted one is withheld.
fn file_diff(managed: &ManagedFile, found: &Comparison) -> FileDiff {
    let state = if managed.conflicted {
        FileState::Conflicted
    } else {
        found.state()
    };
    let withheld = is_denied(&managed.path);
    FileDiff {
        path: Label::of(&managed.path),
        state: state.name(),
        withheld,
        lines: if withheld {
            Vec::new()
        } else {
            local_diff(found)
        },
    }
}

fn unreadable_file((managed, found): &(&ManagedFile, Comparison)) -> Option<UnreadableFile> {
    match &found.current {
        Current::Unreadable(problem) => Some(UnreadableFile {
            path: Label::of(&managed.path),
            reason: problem.to_string(),
        }),
        _ => None,
    }
}
