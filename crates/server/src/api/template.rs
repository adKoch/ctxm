//! `getTemplate`: one template as its `template.toml` writes it, links not expanded, and the
//! library commit it was read at (the `readAt` of `setTemplateDescription`)
//! (`LibraryStore::read_template`, `Manifest::parse`), with what it inherits from
//! (`lineage.rs`, shared with `listTemplates`); with `version=`, the same reads in the library as
//! it was at that release (`versions.rs`). Its reading, name and merge-type checks are shared
//! with the template editor's operations (`editable.rs`, `author.rs`).

use std::str::FromStr;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    check_storable, EntryProblem, Item, Library, LibraryError, LibraryStore, Manifest, ReadFrom,
};
use ctxm_core::MergeType;
use ctxm_library_git::GitLibrary;
use serde::Serialize;

use super::library::{open_library, variables, Variable};
use super::lineage::{lineage_answer, LineageAnswer};
use super::presets::{list_presets, PresetSummaryAnswer};
use super::request::Params;
use super::text::Label;
use super::versions::{ReadAt, Released, Requested, TemplateAt};
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Template {
    name: Label,
    commit: String,
    format: u8,
    description: Option<Label>,
    forked_from: Vec<Label>,
    variables: Vec<Variable>,
    presets: Vec<PresetSummaryAnswer>,
    items: Vec<TemplateItem>,
    lineage: LineageAnswer,
    version: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum TemplateItem {
    Link {
        template: Label,
    },
    #[serde(rename_all = "camelCase")]
    Fragment {
        fragment: Label,
        target: Label,
        merge_type: Option<&'static str>,
        render: bool,
    },
}

/// The state of the library a template is read in: its two ports there, and what the answer
/// says of it.
struct ReadIn<'a> {
    library: Library<'a>,
    at: ReadAt,
    from: ReadFrom,
}

pub async fn get_template(
    State(state): State<AppState>,
    Params(query): Params<TemplateAt>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let requested = query.checked()?;
        ok(requested_template(&library, &requested)?)
    })
    .await
}

/// The template the request names, now or at the release of its version.
fn requested_template(library: &GitLibrary, requested: &Requested) -> Result<Template, ApiError> {
    let Some(version) = &requested.version else {
        return template_now(library, &requested.name);
    };
    let released = Released::find(library, &requested.name, version)?;
    template_released(library, &released)
}

/// As the library holds it now: the one state the template editor edits.
fn template_now(library: &GitLibrary, name: &str) -> Result<Template, ApiError> {
    let manifest = read_manifest(library, name)?;
    let read_in = ReadIn {
        library: Library::of(library),
        at: ReadAt::now(library),
        from: ReadFrom::Now,
    };
    template(name, manifest, read_in)
}

/// As the library was at the release: its plain links are read there too, as a link to that
/// version reads them (REQ-010 §3).
fn template_released(library: &GitLibrary, released: &Released) -> Result<Template, ApiError> {
    let content = released.open(library)?;
    let name = released.reference.name();
    let manifest = read_manifest(content.as_ref(), name)?;
    let read_in = ReadIn {
        library: Library::of(library).over(content.as_ref()),
        at: ReadAt::of(released),
        from: ReadFrom::Release {
            reference: released.reference.clone(),
            release: released.release.clone(),
        },
    };
    template(name, manifest, read_in)
}

/// The server's one template-name check, for `getTemplate`, `previewTemplate`,
/// `listTemplateVersions`, `setTemplateDescription` and the template editor's operations: a name
/// the library can never hold (not canonical, or with a `.git` segment) is malformed, not
/// unknown, so it is refused before the library is read, as compose refuses it in the core. The
/// store only takes canonical names.
pub(super) fn check_name(name: &str) -> Result<(), ApiError> {
    check_storable(name).map_err(|problem| {
        refusal::library(LibraryError::InvalidName {
            name: name.to_string(),
            version: None,
            problem,
        })
    })
}

pub(super) fn read_manifest(library: &dyn LibraryStore, name: &str) -> Result<Manifest, ApiError> {
    let text = read_text(library, name)?;
    Manifest::parse(name, &text).map_err(refusal::library)
}

/// The template's `template.toml`, its name checked first; none is `404 template-not-found`.
pub(super) fn read_text(library: &dyn LibraryStore, name: &str) -> Result<String, ApiError> {
    check_name(name)?;
    let text = library.read_template(name).map_err(refusal::store)?;
    text.ok_or_else(|| {
        refusal::library(LibraryError::UnknownTemplate {
            template: name.to_string(),
            linked_from: None,
        })
    })
}

fn template(name: &str, manifest: Manifest, read_in: ReadIn<'_>) -> Result<Template, ApiError> {
    let items = manifest.items.iter().enumerate();
    let items = items
        .map(|(index, item)| template_item(name, index + 1, item))
        .collect::<Result<_, _>>()?;
    let presets = list_presets(read_in.library, &manifest, &read_in.from)?;
    Ok(Template {
        name: Label::of(name),
        commit: read_in.at.commit,
        format: manifest.format.number(),
        description: manifest.description.as_deref().map(Label::of),
        forked_from: Label::all(&manifest.forked_from),
        variables: variables(&manifest.variables),
        presets,
        items,
        lineage: lineage_answer(read_in.library, name, &manifest)?,
        version: read_in.at.version,
    })
}

/// `number` counts the entries from 1, as the core's errors name them.
fn template_item(name: &str, number: usize, item: &Item) -> Result<TemplateItem, ApiError> {
    Ok(match item {
        Item::Link(linked) => TemplateItem::Link {
            template: Label::of(linked),
        },
        Item::Fragment(fragment) => TemplateItem::Fragment {
            fragment: Label::of(&fragment.fragment),
            target: Label::of(&fragment.target),
            merge_type: known_merge_type(fragment.merge_type.as_deref())
                .map_err(|unknown| unknown_merge_type(name, item.label(number), unknown))?,
            render: fragment.render,
        },
    })
}

/// The merge type's name, or the unknown name written.
pub(super) fn known_merge_type(written: Option<&str>) -> Result<Option<&'static str>, String> {
    let Some(written) = written else {
        return Ok(None);
    };
    let known = MergeType::from_str(written).map_err(|_| written.to_string())?;
    Ok(Some(known.name()))
}

/// Refused (422), as flattening refuses it.
pub(super) fn unknown_merge_type(name: &str, entry: String, unknown: String) -> ApiError {
    refusal::library(LibraryError::InvalidEntry {
        template: name.to_string(),
        entry,
        problem: EntryProblem::UnknownMergeType(unknown),
    })
}
