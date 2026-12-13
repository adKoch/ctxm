//! The project's own layer (REQ-009 §2.5, §2a.7; ADR-022 §1): a draft's own fragments flatten
//! last, on top of every template, each entry marked as the project's own.

use std::collections::HashSet;

use super::error::{EntryProblem, LibraryError};
use super::flatten::{flatten_listed, Listed};
use super::flattened::{FlatEntry, Flattened};
use super::handle::Library;
use super::paths::check_relative;
use super::reading::ReadFrom;
use crate::draft::OwnFragment;
use crate::history::OwnFolder;

/// The `source` of an own entry. No template can have this name (`check_relative` refuses `.`),
/// so an own entry and a template's are always told apart.
pub const OWN_LAYER: &str = ".";

/// The project's own fragments, in order, and the folder their content was read from.
#[derive(Debug, Clone, Copy)]
pub struct OwnLayer<'a> {
    pub fragments: &'a [OwnFragment],
    pub folder: OwnFolder,
}

/// Flattens `templates` as `flatten_list` does, then adds the own fragments after every
/// template's entries, in their order. An own entry's `fragment` is where its content was read
/// (`OwnFolder::content_path`), so an error names the file the user knows; its `source` is
/// `OWN_LAYER`. With no own fragments the result is `flatten_list`'s.
///
/// Own targets follow the path rules of a template's (`check_relative`, each once); the draft
/// checks the rest (case, `.ctxm/`) when it is stored and read.
pub fn flatten_with_own(
    library: Library<'_>,
    templates: &[String],
    own: OwnLayer<'_>,
) -> Result<Flattened, LibraryError> {
    let listed: Vec<Listed> = templates.iter().map(|name| Listed::now(name)).collect();
    flatten_listed_with_own(library, &listed, own)
}

/// `flatten_with_own` for templates read each from its own state of the library (`flatten_listed`).
pub fn flatten_listed_with_own(
    library: Library<'_>,
    templates: &[Listed],
    own: OwnLayer<'_>,
) -> Result<Flattened, LibraryError> {
    let own_entries = own_entries(own)?;
    let mut whole = flatten_listed(library, templates)?;
    whole.entries.extend(own_entries);
    Ok(whole)
}

pub(crate) fn own_entries(own: OwnLayer<'_>) -> Result<Vec<FlatEntry>, LibraryError> {
    let mut targets = HashSet::new();
    for (index, fragment) in own.fragments.iter().enumerate() {
        let label = format!("own fragment {}", index + 1);
        check_target(&label, &fragment.target)?;
        if !targets.insert(fragment.target.as_str()) {
            return Err(refuse(&label, EntryProblem::Duplicate));
        }
    }
    let entry = |fragment| own_entry(fragment, own.folder);
    Ok(own.fragments.iter().map(entry).collect())
}

fn check_target(label: &str, target: &str) -> Result<(), LibraryError> {
    check_relative(target).map_err(|problem| {
        let path = target.to_string();
        let field = "target";
        refuse(
            label,
            EntryProblem::UnsafePath {
                field,
                path,
                problem,
            },
        )
    })
}

fn own_entry(fragment: &OwnFragment, folder: OwnFolder) -> FlatEntry {
    FlatEntry {
        fragment: folder.content_path(&fragment.target),
        target: fragment.target.clone(),
        merge_type: fragment.merge_type,
        render: fragment.render,
        target_format: super::TemplateFormat::V1,
        source: OWN_LAYER.to_string(),
        read_from: ReadFrom::Now,
    }
}

fn refuse(entry: &str, problem: EntryProblem) -> LibraryError {
    LibraryError::InvalidEntry {
        template: OWN_LAYER.to_string(),
        entry: entry.to_string(),
        problem,
    }
}
