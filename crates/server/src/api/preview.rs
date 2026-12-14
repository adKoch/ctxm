//! `previewTemplate`: the flattened template in apply order, as `ctxm show <template>` prints it
//! (`library::flatten`); with `version=`, as `ctxm show <template>@<version>` reads it
//! (`library::flatten_at`): the template as a link to that version reads it (REQ-010 §3). With
//! `preset=`, resolves ordered presets and renders format-2 targets (`Flattened::preview_targets`,
//! REQ-014).

use std::collections::BTreeMap;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    flatten, flatten_at, Flattened, FlattenedAt, Library, PresetScope,
    PreviewEntry as CorePreviewEntry, ReadFrom, Version,
};
use ctxm_core::rendering::{RenderContext, Renderer, VariableLayers};
use ctxm_library_git::GitLibrary;
use serde::{Deserialize, Serialize};

use super::library::{open_library, variables, Variable};
use super::presets::{parse_preset_query, render_refusal, resolve_presets};
use super::request::Params;
use super::template::read_manifest;
use super::text::Label;
use super::versions::{checked_name, ReadAt, Released, TemplateAt};
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

/// `?name=[&version=][&preset=]`: raw template name, optional version, optional comma-separated
/// preset list. Any other parameter is refused (`bad-request`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewQuery {
    pub name: String,
    pub version: Option<String>,
    pub preset: Option<String>,
}

struct PreviewRequested {
    name: String,
    version: Option<Version>,
    presets: Vec<String>,
}

impl PreviewQuery {
    fn checked(self) -> Result<PreviewRequested, ApiError> {
        let base = TemplateAt {
            name: self.name,
            version: self.version,
        }
        .checked()?;
        let presets = parse_preset_query(self.preset.as_deref())?;
        Ok(PreviewRequested {
            name: base.name,
            version: base.version,
            presets,
        })
    }
}

#[derive(Serialize)]
struct Preview {
    template: Label,
    commit: String,
    presets: Vec<Label>,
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
    unrendered: bool,
    source: Label,
}

pub async fn preview_template(
    State(state): State<AppState>,
    Params(query): Params<PreviewQuery>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let requested = query.checked()?;
        ok(requested_preview(&library, &requested)?)
    })
    .await
}

/// The template the request names, flattened now or at the release of its version.
fn requested_preview(
    library: &GitLibrary,
    requested: &PreviewRequested,
) -> Result<Preview, ApiError> {
    let Some(version) = &requested.version else {
        return preview_now(library, requested);
    };
    preview_released(library, requested, version)
}

struct ResolvedPreview {
    flattened: Flattened,
    preset_values: Option<BTreeMap<String, String>>,
    read_at: ReadAt,
}

fn preview_now(library: &GitLibrary, requested: &PreviewRequested) -> Result<Preview, ApiError> {
    let flattened = flatten(Library::of(library), &requested.name).map_err(refusal::library)?;
    let preset_values = if requested.presets.is_empty() {
        None
    } else {
        let manifest = read_manifest(library, &requested.name)?;
        let scope = PresetScope::of_manifest(Library::of(library), &manifest, &ReadFrom::Now);
        resolve_presets(scope, &requested.presets)?
    };
    let resolved = ResolvedPreview {
        flattened,
        preset_values,
        read_at: ReadAt::now(library),
    };
    build_preview(requested, resolved)
}

/// Through `flatten_at`, the core function behind `ctxm show <template>@<version>`; the release it
/// read at is the one the answer names, so no second listing can name another.
fn preview_released(
    library: &GitLibrary,
    requested: &PreviewRequested,
    version: &Version,
) -> Result<Preview, ApiError> {
    let reference = checked_name(&requested.name)?.at(version.clone());
    let FlattenedAt { flattened, release } =
        flatten_at(Library::of(library), &reference).map_err(refusal::library)?;
    let released = Released::of_read(reference, release)?;
    let preset_values = if requested.presets.is_empty() {
        None
    } else {
        let content = released.open(library)?;
        let manifest = read_manifest(content.as_ref(), released.reference.name())?;
        let from = ReadFrom::Release {
            reference: released.reference.clone(),
            release: released.release.clone(),
        };
        let scope = PresetScope::of_manifest(Library::of(library), &manifest, &from);
        resolve_presets(scope, &requested.presets)?
    };
    let resolved = ResolvedPreview {
        flattened,
        preset_values,
        read_at: ReadAt::of(&released),
    };
    build_preview(requested, resolved)
}

fn build_preview(
    requested: &PreviewRequested,
    resolved: ResolvedPreview,
) -> Result<Preview, ApiError> {
    let context = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&resolved.flattened.variables),
            preset_values: resolved.preset_values.as_ref(),
            project_values: None,
            instance_values: None,
        },
        None,
    );
    let entries = resolved
        .flattened
        .preview_targets(&Renderer::new(), &context)
        .map_err(render_refusal)?;
    Ok(Preview {
        template: Label::of(&requested.name),
        commit: resolved.read_at.commit,
        presets: Label::all(&requested.presets),
        entries: entries.iter().map(preview_entry).collect(),
        variables: variables(&resolved.flattened.variables),
        version: resolved.read_at.version,
    })
}

/// `default` when no template names a merge type, as porcelain prints it.
fn preview_entry(item: &CorePreviewEntry) -> PreviewEntry {
    let entry = &item.entry;
    PreviewEntry {
        fragment: Label::of(&entry.fragment),
        target: Label::of(&entry.target),
        merge_type: entry.merge_type.map_or("default", |kind| kind.name()),
        rendered: entry.render,
        unrendered: item.unrendered,
        source: Label::of(&entry.source),
    }
}
