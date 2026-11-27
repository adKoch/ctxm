//! `getTemplateForEditing`: a local template as the template editor edits it (REQ-004, ADR-019):
//! each entry with its fragment's content, target, merge type, `render` and code marks, the
//! variables, the description and the commit read, which a save sends back as `readAt`. The
//! marks are the ones the core's plan gives the template unchanged (`plan_template_edit`), so a
//! save marks alike; a template the core cannot plan (a missing link or fragment) is refused as
//! its save would be. Content of a denylisted fragment or target is withheld.

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    plan_template_edit, AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, Item, Library,
    LibraryStore, Manifest,
};
use serde::Serialize;

use super::author::{Entries, PlacedEntry, Placement};
use super::library::{open_library, variables, TemplateName, Variable};
use super::request::Params;
use super::template::read_manifest;
use super::text::{Content, Label};
use super::{blocking, ok, refusal, ApiError};
use crate::denylist::is_denied;
use crate::state::AppState;

#[derive(Serialize)]
struct EditableTemplate {
    name: Label,
    commit: String,
    description: Option<Label>,
    variables: Vec<Variable>,
    entries: Vec<EditableEntry>,
}

/// A fragment that is a file comes with its content; a directory fragment (a skill) with its
/// files, which an edit can only keep.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum EditableEntry {
    Link {
        template: Label,
    },
    File {
        #[serde(flatten)]
        placement: Placement,
        executable: bool,
        withheld: bool,
        content: Option<Content>,
    },
    Directory {
        #[serde(flatten)]
        placement: Placement,
        files: Vec<Label>,
    },
}

pub async fn get_template_for_editing(
    State(state): State<AppState>,
    Params(query): Params<TemplateName>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let manifest = read_manifest(&library, &query.name)?;
        let unchanged = unchanged(&query.name, &manifest);
        let plan =
            plan_template_edit(Library::of(&library), &unchanged).map_err(refusal::authoring)?;
        let placed = Entries {
            template: &query.name,
        }
        .all(&plan.entries)?;
        let entries = placed.into_iter().map(|entry| editable(&library, entry));
        ok(EditableTemplate {
            name: Label::of(&query.name),
            commit: library.commit(),
            description: manifest.description.as_deref().map(Label::of),
            variables: variables(&manifest.variables),
            entries: entries.collect::<Result<_, _>>()?,
        })
    })
    .await
}

/// The template as it is stored, every fragment kept: a save of it changes nothing.
fn unchanged(name: &str, manifest: &Manifest) -> AuthorRequest {
    AuthorRequest {
        name: name.to_string(),
        description: manifest.description.clone(),
        variables: manifest.variables.clone(),
        entries: manifest.items.iter().map(kept).collect(),
    }
}

fn kept(item: &Item) -> AuthoredEntry {
    match item {
        Item::Link(linked) => AuthoredEntry::Link(linked.clone()),
        Item::Fragment(fragment) => AuthoredEntry::File(AuthoredFile {
            target: fragment.target.clone(),
            merge_type: fragment.merge_type.clone(),
            render: fragment.render,
            fragment: FragmentSource::Kept(fragment.fragment.clone()),
        }),
    }
}

fn editable(library: &dyn LibraryStore, entry: PlacedEntry) -> Result<EditableEntry, ApiError> {
    let placement = match entry {
        PlacedEntry::Link(template) => return Ok(EditableEntry::Link { template }),
        PlacedEntry::Fragment(placement) => placement,
    };
    let path = placement.fragment.raw().to_string();
    match library.read_fragment(&path).map_err(refusal::store)? {
        Some(bytes) => file(library, placement, &bytes),
        None => directory(library, placement),
    }
}

fn file(
    library: &dyn LibraryStore,
    placement: Placement,
    bytes: &[u8],
) -> Result<EditableEntry, ApiError> {
    let path = placement.fragment.raw();
    let withheld = is_denied(path) || is_denied(placement.target.raw());
    Ok(EditableEntry::File {
        executable: library.is_executable(path).map_err(refusal::store)?,
        withheld,
        content: (!withheld).then(|| Content::of(bytes)),
        placement,
    })
}

/// The plan flattened the template, so a fragment that is no file is a directory.
fn directory(library: &dyn LibraryStore, placement: Placement) -> Result<EditableEntry, ApiError> {
    let files = library.list_fragment_files(placement.fragment.raw());
    Ok(EditableEntry::Directory {
        files: Label::all(&files.map_err(refusal::store)?),
        placement,
    })
}
