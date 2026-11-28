//! `getTemplate`: one template as its `template.toml` writes it, links not expanded, and the
//! library commit it was read at (the `readAt` of `setTemplateDescription`)
//! (`LibraryStore::read_template`, `Manifest::parse`), with what it inherits from
//! (`library::lineage`, shared with `listTemplates`). Its reading, name and merge-type checks are
//! shared with the template editor's operations (`editable.rs`, `author.rs`).

use std::str::FromStr;

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    check_storable, lineage, Ancestor, AncestorKind, EntryProblem, Item, Library, LibraryError,
    LibraryStore, Manifest,
};
use ctxm_core::MergeType;
use ctxm_library_git::GitLibrary;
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
    lineage: LineageAnswer,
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
        ok(template(&library, &query.name, manifest)?)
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
            version: None,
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

/// Read at the library's commit, the one `readAt` takes.
fn template(library: &GitLibrary, name: &str, manifest: Manifest) -> Result<Template, ApiError> {
    let items = manifest.items.iter().enumerate();
    let items = items
        .map(|(index, item)| template_item(name, index + 1, item))
        .collect::<Result<_, _>>()?;
    Ok(Template {
        name: Label::of(name),
        commit: library.commit(),
        description: manifest.description.as_deref().map(Label::of),
        forked_from: Label::all(&manifest.forked_from),
        variables: variables(&manifest.variables),
        items,
        lineage: lineage_answer(Library::of(library), name, &manifest)?,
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

/// What a template inherits from (REQ-006): `library::lineage`, for `getTemplate` and
/// `listTemplates`.
#[derive(Serialize)]
pub(super) struct LineageAnswer {
    ancestors: Vec<AncestorAnswer>,
    problem: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AncestorAnswer {
    #[serde(flatten)]
    kind: KindAnswer,
    template: Label,
    in_library: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum KindAnswer {
    Direct,
    Indirect { via: Label },
    Forked { commit: Option<Label> },
}

/// A broken link or a cycle is the answer's `problem`, never a refusal.
pub(super) fn lineage_answer(
    library: Library<'_>,
    name: &str,
    manifest: &Manifest,
) -> Result<LineageAnswer, ApiError> {
    let found = lineage(library, name, manifest).map_err(refusal::store)?;
    Ok(LineageAnswer {
        ancestors: found.ancestors.iter().map(ancestor_answer).collect(),
        problem: found.problem.map(|problem| problem.to_string()),
    })
}

fn ancestor_answer(ancestor: &Ancestor) -> AncestorAnswer {
    let kind = match &ancestor.kind {
        AncestorKind::Direct => KindAnswer::Direct,
        AncestorKind::Indirect { via } => KindAnswer::Indirect {
            via: Label::of(via),
        },
        AncestorKind::Forked { commit } => KindAnswer::Forked {
            commit: commit.as_deref().map(Label::of),
        },
    };
    AncestorAnswer {
        kind,
        template: Label::of(&ancestor.template),
        in_library: ancestor.in_library,
    }
}
