//! `getFragment`: a fragment file's content or a directory fragment's files
//! (`LibraryStore::{fragment_exists, read_fragment, is_executable, list_fragment_files}`). A
//! denylisted file is listed with its content withheld.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use ctxm_core::library::{check_relative, escaped, LibraryStore};
use serde::{Deserialize, Serialize};

use super::library::open_library;
use super::request::Params;
use super::text::{Content, Label};
use super::{blocking, ok, refusal, ApiError};
use crate::denylist::is_denied;
use crate::state::AppState;

/// Closed to `path`: a fragment is read as the library is now, so a `version` is refused, never
/// ignored (a page at an earlier version never shows today's content as that version's).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FragmentPath {
    path: String,
}

#[derive(Serialize)]
struct Fragment {
    path: Label,
    kind: &'static str,
    executable: bool,
    withheld: bool,
    content: Option<Content>,
    files: Vec<Label>,
}

pub async fn get_fragment(
    State(state): State<AppState>,
    Params(query): Params<FragmentPath>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        ok(fragment(&library, &query.path)?)
    })
    .await
}

/// The store only takes canonical paths, so the path is checked before it is read.
fn fragment(library: &dyn LibraryStore, path: &str) -> Result<Fragment, ApiError> {
    check_relative(path).map_err(|problem| refused_path(path, &problem.to_string()))?;
    if !library.fragment_exists(path).map_err(refusal::store)? {
        return Err(not_found(path));
    }
    match library.read_fragment(path).map_err(refusal::store)? {
        Some(bytes) => file(library, path, &bytes),
        None => directory(library, path),
    }
}

fn file(library: &dyn LibraryStore, path: &str, bytes: &[u8]) -> Result<Fragment, ApiError> {
    let withheld = is_denied(path);
    Ok(Fragment {
        path: Label::of(path),
        kind: "file",
        executable: library.is_executable(path).map_err(refusal::store)?,
        withheld,
        content: (!withheld).then(|| Content::of(bytes)),
        files: Vec::new(),
    })
}

/// A directory's file list is names only, so it is never withheld.
fn directory(library: &dyn LibraryStore, path: &str) -> Result<Fragment, ApiError> {
    let files = library.list_fragment_files(path).map_err(refusal::store)?;
    Ok(Fragment {
        path: Label::of(path),
        kind: "directory",
        executable: false,
        withheld: false,
        content: None,
        files: Label::all(&files),
    })
}

fn refused_path(path: &str, problem: &str) -> ApiError {
    ApiError::bad_request(format!(
        "fragment path `{}` is refused: {problem}",
        escaped(path)
    ))
}

fn not_found(path: &str) -> ApiError {
    let message = format!("the library has no fragment `{}`", escaped(path));
    ApiError::new(StatusCode::NOT_FOUND, "fragment-not-found", message)
}
