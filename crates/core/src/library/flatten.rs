//! Flattening: links expanded in place, a template reached twice at one pin included once, own
//! entries overriding linked ones (ADR-003). A link with a version reads its template, and
//! everything that template brings, as at that release (`reading.rs`); one template at two pins
//! is two layers, the later one winning where both write an entry (`layer.rs`, REQ-010 §2.4a).

mod level;
mod named;
mod walk;

use std::collections::BTreeMap;

use super::error::LibraryError;
use super::flattened::{settle, Candidate, FlatEntry, Flattened};
use super::handle::Library;
use super::layer::Layer;
use super::reading::ReadFrom;
use super::version::TemplateReference;

pub(super) use walk::Replacement;
use walk::Walk;

/// Resolves `template` and everything it links into one ordered list. Nothing is returned when
/// any template reached is broken, in a cycle or unsafe (ADR-008), or a link names a version its
/// template has no release of.
///
/// Two entries with the same fragment and target are one entry: it keeps the position of its
/// first appearance, and the outer template's settings win over a linked template's.
pub fn flatten(library: Library<'_>, template: &str) -> Result<Flattened, LibraryError> {
    flatten_list(library, &[template.to_string()])
}

/// Resolves an ordered list of templates as one whole, as if a links-only template linked them in
/// that order (ADR-022 §1). The whole has no name of its own: every entry's `source` is a real
/// template and `template` lists the names (`a, b`). A missing, broken or looping template is
/// refused as when a template links it. The names are names: none is read at a version.
pub fn flatten_list(library: Library<'_>, templates: &[String]) -> Result<Flattened, LibraryError> {
    walk_list(library, templates).map(|walked| walked.flattened)
}

/// A template the caller names, and the state of the library it is read from: the library as it
/// is now, or the one a project pinned the template to (`ReadFrom`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    pub from: ReadFrom,
}

impl Listed {
    /// `name`, read as the library is now.
    pub fn now(name: &str) -> Self {
        Self {
            name: name.to_string(),
            from: ReadFrom::Now,
        }
    }
}

/// Resolves `templates` as `flatten_list` does, each read from its own state of the library, as
/// a project reads the templates it pinned (REQ-010 §2.6). A link without a version is read where
/// the template linking it is read.
pub fn flatten_listed(
    library: Library<'_>,
    templates: &[Listed],
) -> Result<Flattened, LibraryError> {
    walk_with(Walk::new(library), templates).map(|walked| walked.flattened)
}

/// Resolves the template `reference` names as at the release of its version, and everything it
/// brings as `flatten` reads a link with that version (REQ-010 §3); without a version, as
/// `flatten` does. `template` is the reference as written (`coding@2.0`). A version the
/// template has no release of is refused (`UnknownVersion`, linked from no template).
pub fn flatten_at(
    library: Library<'_>,
    reference: &TemplateReference,
) -> Result<Flattened, LibraryError> {
    let part = Walk::new(library).include_reference(reference)?;
    Ok(Flattened {
        template: reference.to_string(),
        entries: part.entries,
        variables: part.variables,
    })
}

/// A flattening of a list of templates and the layers it read, for the clash warning.
pub(super) struct Walked {
    pub flattened: Flattened,
    pub layers: Vec<Layer>,
}

/// Flattens `templates` as `flatten_list` does, keeping the layers.
pub(super) fn walk_list(
    library: Library<'_>,
    templates: &[String],
) -> Result<Walked, LibraryError> {
    walk_listed(library, &listed_now(templates))
}

/// Flattens `templates` as `flatten_listed` does, keeping the layers.
pub(super) fn walk_listed(
    library: Library<'_>,
    templates: &[Listed],
) -> Result<Walked, LibraryError> {
    walk_with(Walk::new(library), templates)
}

/// The layers `walk_listed` would read with `replacement.by` read in place of its layer wherever
/// the project can change the link (`walk/located.rs`): the clash remedy's trial.
pub(super) fn layers_replacing(
    library: Library<'_>,
    templates: &[Listed],
    replacement: Replacement,
) -> Result<Vec<Layer>, LibraryError> {
    let walked = walk_with(Walk::replacing(library, replacement), templates)?;
    Ok(walked.layers)
}

/// `templates` by name, each read as the library is now.
pub(super) fn listed_now(templates: &[String]) -> Vec<Listed> {
    templates.iter().map(|name| Listed::now(name)).collect()
}

fn walk_with(mut walk: Walk<'_>, templates: &[Listed]) -> Result<Walked, LibraryError> {
    let mut whole = Vec::new();
    let mut variables = BTreeMap::new();
    for template in templates {
        let part = walk.include_listed(&template.name, &template.from)?;
        whole.extend(part.entries.into_iter().map(Candidate::linked));
        variables.extend(part.variables);
    }
    let flattened = Flattened {
        template: joined(templates),
        entries: settle(whole),
        variables,
    };
    Ok(Walked {
        flattened,
        layers: walk.into_layers(),
    })
}

/// What one template contributes, settled, with what it links.
#[derive(Default)]
struct Part {
    entries: Vec<FlatEntry>,
    variables: BTreeMap<String, String>,
}

fn joined(templates: &[Listed]) -> String {
    let names: Vec<&str> = templates.iter().map(|t| t.name.as_str()).collect();
    names.join(", ")
}
