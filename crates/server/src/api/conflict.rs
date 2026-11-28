//! `getConflict`: the two sides the merge view shows for a conflicted file. `current` is the file
//! on disk with the markers an update wrote, `rendered` the template's side (the stored copy,
//! `read_rendered`); the code marks and the first marker are the core's (`risks_of`,
//! `find_marker`). A denylisted file is refused before anything is read.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::apply::{risks_of, CodeRisk};
use ctxm_core::history::{read_rendered, ManagedFile, ProjectFile, ProjectFiles};
use ctxm_core::resolve::{find_marker, ResolveError};
use serde::{Deserialize, Serialize};

use super::project::Project;
use super::request::Params;
use super::text::{Content, Label};
use super::{blocking, ok, refusal, ApiError};
use crate::denylist::is_denied;
use crate::state::AppState;

/// `?project=&file=`: a managed file, raw, as the lock lists it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConflictedFile {
    project: String,
    file: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConflictView {
    project: Label,
    path: Label,
    current: Option<Content>,
    rendered: Content,
    executable: bool,
    marks: Vec<&'static str>,
    first_marker: Option<Marker>,
}

#[derive(Serialize)]
struct Marker {
    line: usize,
    text: &'static str,
}

pub async fn get_conflict(
    State(state): State<AppState>,
    Params(query): Params<ConflictedFile>,
) -> Response {
    blocking(move || {
        let project = Project::registered(&state, &query.project)?;
        if is_denied(&query.file) {
            return Err(refusal::denied_path(&query.file));
        }
        let history = project.history()?;
        let managed = conflicted(history.file(&query.file), &query.file)?;
        ok(view(&project, managed)?)
    })
    .await
}

/// The file as the lock lists it, which must be conflicted: `plan_resolve`'s refusals.
fn conflicted<'a>(
    managed: Option<&'a ManagedFile>,
    path: &str,
) -> Result<&'a ManagedFile, ApiError> {
    let managed = managed.ok_or_else(|| ResolveError::NotListed(path.to_string()));
    let managed = managed.map_err(refusal::resolve)?;
    if !managed.conflicted {
        return Err(refusal::resolve(ResolveError::NotConflicted(
            path.to_string(),
        )));
    }
    Ok(managed)
}

fn view(project: &Project, managed: &ManagedFile) -> Result<ConflictView, ApiError> {
    let rendered = read_rendered(&project.files, managed).map_err(refusal::history)?;
    let current = project.files.read(&managed.path);
    let current = current.map_err(|error| refusal::resolve(ResolveError::Unreadable(error)))?;
    let side = Side::of(current.as_ref(), managed, &rendered);
    Ok(ConflictView {
        project: Label::of(&project.path),
        path: Label::of(&managed.path),
        current: current.as_ref().map(|file| Content::of(&file.bytes)),
        rendered: Content::of(&rendered),
        executable: side.executable,
        marks: risks_of(&managed.path, side.bytes, side.executable)
            .into_iter()
            .map(CodeRisk::name)
            .collect(),
        first_marker: current.as_ref().and_then(|file| first_marker(&file.bytes)),
    })
}

/// The side the marks are about: the file on disk, or for a missing file (a modify/delete
/// conflict) the template's side, with the flag the lock records.
struct Side<'a> {
    bytes: &'a [u8],
    executable: bool,
}

impl<'a> Side<'a> {
    fn of(current: Option<&'a ProjectFile>, managed: &ManagedFile, rendered: &'a [u8]) -> Self {
        match current {
            Some(file) => Self {
                bytes: &file.bytes,
                executable: file.executable,
            },
            None => Self {
                bytes: rendered,
                executable: managed.executable,
            },
        }
    }
}

fn first_marker(bytes: &[u8]) -> Option<Marker> {
    find_marker(bytes).map(|marker| Marker {
        line: marker.line,
        text: marker.text,
    })
}
