//! `previewTemplate`: the flattened template in apply order, as `ctxm show <template>` prints it
//! (`library::flatten`); with `version=`, as `ctxm show <template>@<version>` reads it
//! (`library::flatten_at`): the template as a link to that version reads it (REQ-010 §3).

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    flatten, flatten_at, FlatEntry, Flattened, FlattenedAt, Library, Version,
};
use ctxm_library_git::GitLibrary;
use serde::Serialize;

use super::library::{open_library, variables, Variable};
use super::request::Params;
use super::text::Label;
use super::versions::{checked_name, ReadAt, Released, Requested, TemplateAt};
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

#[derive(Serialize)]
struct Preview {
    template: Label,
    commit: String,
    entries: Vec<PreviewEntry>,
    variables: Vec<Variable>,
    version: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewEntry {
    fragment: Label,
    target: Label,
    merge_type: &'static str,
    rendered: bool,
    source: Label,
}

pub async fn preview_template(
    State(state): State<AppState>,
    Params(query): Params<TemplateAt>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let requested = query.checked()?;
        ok(requested_preview(&library, &requested)?)
    })
    .await
}

/// The template the request names, flattened now or at the release of its version.
fn requested_preview(library: &GitLibrary, requested: &Requested) -> Result<Preview, ApiError> {
    let Some(version) = &requested.version else {
        return preview_now(library, &requested.name);
    };
    preview_released(library, &requested.name, version)
}

fn preview_now(library: &GitLibrary, name: &str) -> Result<Preview, ApiError> {
    let flattened = flatten(Library::of(library), name).map_err(refusal::library)?;
    Ok(preview(name, &flattened, ReadAt::now(library)))
}

/// Through `flatten_at`, the core function behind `ctxm show <template>@<version>`; the release it
/// read at is the one the answer names, so no second listing can name another.
fn preview_released(
    library: &GitLibrary,
    name: &str,
    version: &Version,
) -> Result<Preview, ApiError> {
    let reference = checked_name(name)?.at(version.clone());
    let FlattenedAt { flattened, release } =
        flatten_at(Library::of(library), &reference).map_err(refusal::library)?;
    let released = Released::of_read(reference, release)?;
    Ok(preview(
        released.reference.name(),
        &flattened,
        ReadAt::of(&released),
    ))
}

/// `name` is the template's alone: `flatten_at` names the whole `coding@2.0`.
fn preview(name: &str, flattened: &Flattened, read_at: ReadAt) -> Preview {
    Preview {
        template: Label::of(name),
        commit: read_at.commit,
        entries: flattened.entries.iter().map(preview_entry).collect(),
        variables: variables(&flattened.variables),
        version: read_at.version,
    }
}

/// `default` when no template names a merge type, as porcelain prints it.
fn preview_entry(entry: &FlatEntry) -> PreviewEntry {
    PreviewEntry {
        fragment: Label::of(&entry.fragment),
        target: Label::of(&entry.target),
        merge_type: entry.merge_type.map_or("default", |kind| kind.name()),
        rendered: entry.render,
        source: Label::of(&entry.source),
    }
}
