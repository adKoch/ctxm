//! `getTemplate`: one template as its `template.toml` writes it, links not expanded, and the
//! library commit it was read at (the `readAt` of `setTemplateDescription`)
//! (`LibraryStore::read_template`, `Manifest::parse`). Its reading, name and merge-type checks are
//! shared with the template editor's operations (`editable.rs`, `author.rs`).

use std::str::FromStr;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    check_storable, EntryProblem, Item, LibraryError, LibraryStore, Manifest,
};
use ctxm_core::MergeType;
use serde::Serialize;

use super::library::{open_library, variables, TemplateName, Variable};
use super::request::Params;
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Template {
    name: Label,
    commit: String,
    description: Option<Label>,
    forked_from: Vec<Label>,
    variables: Vec<Variable>,
    items: Vec<TemplateItem>,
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

pub async fn get_template(
    State(state): State<AppState>,
    Params(query): Params<TemplateName>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let manifest = read_manifest(&library, &query.name)?;
        ok(template(&query.name, manifest, library.commit())?)
    })
    .await
}

/// The server's one template-name check, for `getTemplate`, `previewTemplate`,
/// `setTemplateDescription` and the template editor's operations: a name the library can never
/// hold (not canonical, or with a `.git` segment) is malformed, not unknown, so it is refused
/// before the library is read, as compose refuses it in the core. The store only takes canonical
/// names.
pub(super) fn check_name(name: &str) -> Result<(), ApiError> {
    check_storable(name).map_err(|problem| {
        refusal::library(LibraryError::InvalidName {
            name: name.to_string(),
            problem,
        })
    })
}

pub(super) fn read_manifest(library: &dyn LibraryStore, name: &str) -> Result<Manifest, ApiError> {
    check_name(name)?;
    let text = library.read_template(name).map_err(refusal::store)?;
    let text = text.ok_or_else(|| {
        refusal::library(LibraryError::UnknownTemplate {
            template: name.to_string(),
            linked_from: None,
        })
    })?;
    Manifest::parse(name, &text).map_err(refusal::library)
}

fn template(name: &str, manifest: Manifest, commit: String) -> Result<Template, ApiError> {
    let items = manifest.items.iter().enumerate();
    let items = items
        .map(|(index, item)| template_item(name, index + 1, item))
        .collect::<Result<_, _>>()?;
    Ok(Template {
        name: Label::of(name),
        commit,
        description: manifest.description.as_deref().map(Label::of),
        forked_from: Label::all(&manifest.forked_from),
        variables: variables(&manifest.variables),
        items,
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
