//! The project's own layer (REQ-009 §2.5, §2a.7; ADR-022 §1): a draft's own fragments flatten
//! last, on top of every template, each entry marked as the project's own.

use std::collections::HashSet;

use super::error::{EntryProblem, LibraryError};
use super::flatten::flatten_list;
use super::flattened::{FlatEntry, Flattened};
use super::handle::Library;
use super::paths::check_relative;
use super::reading::ReadFrom;
use crate::draft::OwnFragment;
use crate::history::own_fragment_path;

/// The `source` of an own entry. No template can have this name (`check_relative` refuses `.`),
/// so an own entry and a template's are always told apart.
pub const OWN_LAYER: &str = ".";

/// Flattens `templates` as `flatten_list` does, then adds `own` after every template's entries,
/// in the draft's order. An own entry's `fragment` is where the draft keeps its content
/// (`own_fragment_path`); its `source` is `OWN_LAYER`. With no own fragments the result is
/// `flatten_list`'s.
///
/// Own targets follow the path rules of a template's (`check_relative`, each once); the draft
/// checks the rest (case, `.ctxm/`) when it is stored and read.
pub fn flatten_with_own(
    library: Library<'_>,
    templates: &[String],
    own: &[OwnFragment],
) -> Result<Flattened, LibraryError> {
    let own_entries = own_entries(own)?;
    let mut whole = flatten_list(library, templates)?;
    whole.entries.extend(own_entries);
    Ok(whole)
}

fn own_entries(own: &[OwnFragment]) -> Result<Vec<FlatEntry>, LibraryError> {
    let mut targets = HashSet::new();
    for (index, fragment) in own.iter().enumerate() {
        let label = format!("own fragment {}", index + 1);
        check_target(&label, &fragment.target)?;
        if !targets.insert(fragment.target.as_str()) {
            return Err(refuse(&label, EntryProblem::Duplicate));
        }
    }
    Ok(own.iter().map(own_entry).collect())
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

fn own_entry(fragment: &OwnFragment) -> FlatEntry {
    FlatEntry {
        fragment: own_fragment_path(&fragment.target),
        target: fragment.target.clone(),
        merge_type: fragment.merge_type,
        render: fragment.render,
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
