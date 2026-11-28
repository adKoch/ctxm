//! `getLibrary` and `listTemplates`: the library at its current commit, read
//! as `ctxm templates` reads it; each listed template says what it inherits from.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{escaped, Library, LibraryStore, Manifest};
use ctxm_library_git::GitLibrary;
use serde::{Deserialize, Serialize};

use super::lineage::{lineage_answer, LineageAnswer};
use super::request::{NoParameters, Params};
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

/// Opens the library the server started with, at its current commit (`HEAD`).
pub fn open_library(state: &AppState) -> Result<GitLibrary, ApiError> {
    let path = &state.library().path;
    if !path.exists() {
        let message = format!(
            "there is no library at \"{}\"; create one with `ctxm library init`",
            escaped(&path.to_string_lossy())
        );
        return Err(ApiError::new(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "library-unreadable",
            message,
        ));
    }
    GitLibrary::open(path).map_err(refusal::opening)
}

#[derive(Serialize)]
struct LibraryAnswer {
    origin: &'static str,
    path: Label,
    commit: String,
}

pub async fn get_library(State(state): State<AppState>, _: Params<NoParameters>) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let place = state.library();
        ok(LibraryAnswer {
            origin: place.origin,
            path: Label::of(&place.path.to_string_lossy()),
            commit: library.commit(),
        })
    })
    .await
}

#[derive(Serialize)]
struct TemplateList {
    commit: String,
    templates: Vec<TemplateSummary>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TemplateSummary {
    name: Label,
    description: Option<Label>,
    made_by_copy: bool,
    problem: Option<String>,
    /// `None` when its `template.toml` cannot be read: nothing is known.
    lineage: Option<LineageAnswer>,
}

pub async fn list_templates(State(state): State<AppState>, _: Params<NoParameters>) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let names = library.list_templates().map_err(refusal::store)?;
        let templates = names
            .iter()
            .map(|name| summary(&library, name))
            .collect::<Result<_, _>>()?;
        ok(TemplateList {
            commit: library.commit(),
            templates,
        })
    })
    .await
}

/// A template whose `template.toml` cannot be read is still listed, with its problem.
fn summary(library: &GitLibrary, name: &str) -> Result<TemplateSummary, ApiError> {
    let text = library.read_template(name).map_err(refusal::store)?;
    let parsed = Manifest::parse(name, text.as_deref().unwrap_or_default());
    match parsed {
        Ok(manifest) => readable_summary(library, name, &manifest),
        Err(error) => Ok(TemplateSummary {
            name: Label::of(name),
            description: None,
            made_by_copy: false,
            problem: Some(error.to_string()),
            lineage: None,
        }),
    }
}

fn readable_summary(
    library: &GitLibrary,
    name: &str,
    manifest: &Manifest,
) -> Result<TemplateSummary, ApiError> {
    Ok(TemplateSummary {
        name: Label::of(name),
        description: manifest.description.as_deref().map(Label::of),
        made_by_copy: !manifest.forked_from.is_empty(),
        problem: None,
        lineage: Some(lineage_answer(Library::of(library), name, manifest)?),
    })
}

/// `?name=`: the template's raw name. Any other parameter is refused (`bad-request`): a
/// `version` too, so an operation that reads only the library as it is now never seems to read
/// a release.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateName {
    pub name: String,
}

#[derive(Serialize)]
pub struct Variable {
    name: Label,
    value: Label,
}

/// Sorted by name: the map is.
pub fn variables(values: &std::collections::BTreeMap<String, String>) -> Vec<Variable> {
    let each = values.iter().map(|(name, value)| Variable {
        name: Label::of(name),
        value: Label::of(value),
    });
    each.collect()
}
