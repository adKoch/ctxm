//! Shared preset and template-instance response types, query parsing and refusals for contract
//! 0.8.0 (REQ-014): `PresetSummary` on `getTemplate`, `preset=` on `previewTemplate`, and
//! `TemplateInstance` on `getIncoming` and `getDraftPreview`.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use ctxm_core::draft::DraftInstance;
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::{
    parse_preset_list, Library, Manifest, PresetError, PresetScope, PresetSource, PresetSummary,
    ReadFrom,
};
use ctxm_core::rendering::RenderError;
use serde::Serialize;

use super::library::{variables, Variable};
use super::request::unreadable_value;
use super::text::Label;
use super::{refusal, ApiError};

/// One preset available to a template (`PresetSummary` in the contract).
#[derive(Serialize)]
pub struct PresetSummaryAnswer {
    name: Label,
    description: Option<Label>,
    source: &'static str,
    variables: Vec<Variable>,
}

/// One applied or drafted template instance (`TemplateInstance` in the contract).
#[derive(Serialize)]
pub struct TemplateInstanceAnswer {
    template: Label,
    presets: Vec<Label>,
    label: Label,
}

impl PresetSummaryAnswer {
    pub fn of(summary: &PresetSummary) -> Self {
        Self {
            name: Label::of(&summary.name),
            description: summary.description.as_deref().map(Label::of),
            source: source_word(summary.source),
            variables: variables(&summary.variables),
        }
    }
}

impl TemplateInstanceAnswer {
    pub fn of_applied(applied: &AppliedTemplate) -> Self {
        Self {
            template: Label::of(&applied.name),
            presets: Label::all(&applied.presets),
            label: Label::of(&applied.label()),
        }
    }

    pub fn of_draft(drafted: &DraftInstance) -> Self {
        Self {
            template: Label::of(&drafted.name),
            presets: Label::all(&drafted.presets),
            label: Label::of(&drafted.label()),
        }
    }
}

/// Lists every preset available to `manifest` at `from`, sorted by name.
pub fn list_presets(
    library: Library<'_>,
    manifest: &Manifest,
    from: &ReadFrom,
) -> Result<Vec<PresetSummaryAnswer>, ApiError> {
    let available = PresetScope::of_manifest(library, manifest, from)
        .list_available()
        .map_err(preset_refusal)?;
    Ok(available.iter().map(PresetSummaryAnswer::of).collect())
}

/// Resolves `presets` in `scope`; returns `None` when `presets` is empty.
pub fn resolve_presets(
    scope: PresetScope<'_>,
    presets: &[String],
) -> Result<Option<BTreeMap<String, String>>, ApiError> {
    if presets.is_empty() {
        return Ok(None);
    }
    scope.resolve(presets).map(Some).map_err(preset_refusal)
}

/// Parses an optional `preset=` query parameter; malformed, empty or duplicate lists are refused
/// as `400 bad-request` without echoing the value.
pub fn parse_preset_query(raw: Option<&str>) -> Result<Vec<String>, ApiError> {
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    parse_preset_list(raw).map_err(|_| unreadable_value())
}

/// Maps a core `PresetError` to the contract's HTTP status and word.
pub fn preset_refusal(error: PresetError) -> ApiError {
    match error {
        PresetError::Store(error) => refusal::store(error),
        PresetError::EmptyList
        | PresetError::InvalidName { .. }
        | PresetError::Duplicate { .. } => unreadable_value(),
        PresetError::Unknown { .. }
        | PresetError::Unreadable { .. }
        | PresetError::InvalidVariable { .. } => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "library-error",
            error.to_string(),
        ),
    }
}

/// Maps a target-preview `RenderError` (syntax or sandbox failure) to `422 library-error`.
pub fn render_refusal(error: RenderError) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "library-error",
        error.to_string(),
    )
}

fn source_word(source: PresetSource) -> &'static str {
    match source {
        PresetSource::Library => "library",
        PresetSource::Template => "template",
    }
}
