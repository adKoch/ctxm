//! `getLibrary`, `listTemplates` and `previewTemplate`: the library at its current commit, read
//! as `ctxm templates` and `ctxm show` read it; each listed template says what it inherits from.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{escaped, flatten, FlatEntry, Flattened, LibraryStore, Manifest};
use ctxm_library_git::GitLibrary;
use serde::{Deserialize, Serialize};

use super::request::Params;
use super::template::{check_name, lineage_answer, LineageAnswer};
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
struct Library {
    origin: &'static str,
    path: Label,
    commit: String,
}

pub async fn get_library(State(state): State<AppState>) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let place = state.library();
        ok(Library {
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

pub async fn list_templates(State(state): State<AppState>) -> Response {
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
        lineage: Some(lineage_answer(
            ctxm_core::library::Library::of(library),
            name,
            manifest,
        )?),
    })
}

/// `?name=`: the template's raw name.
#[derive(Deserialize)]
pub struct TemplateName {
    pub name: String,
}

#[derive(Serialize)]
struct Preview {
    template: Label,
    commit: String,
    entries: Vec<PreviewEntry>,
    variables: Vec<Variable>,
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

#[derive(Serialize)]
pub struct Variable {
    name: Label,
    value: Label,
}

pub async fn preview_template(
    State(state): State<AppState>,
    Params(query): Params<TemplateName>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        check_name(&query.name)?;
        let flattened = flatten(ctxm_core::library::Library::of(&library), &query.name)
            .map_err(refusal::library)?;
        ok(preview(&flattened, library.commit()))
    })
    .await
}

fn preview(flattened: &Flattened, commit: String) -> Preview {
    Preview {
        template: Label::of(&flattened.template),
        commit,
        entries: flattened.entries.iter().map(preview_entry).collect(),
        variables: variables(&flattened.variables),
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

/// Sorted by name: the map is.
pub fn variables(values: &std::collections::BTreeMap<String, String>) -> Vec<Variable> {
    let each = values.iter().map(|(name, value)| Variable {
        name: Label::of(name),
        value: Label::of(value),
    });
    each.collect()
}
