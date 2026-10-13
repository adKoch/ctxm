//! Joining templates into a new one (ADR-003), by copy (a new template made of copies of existing
//! ones) or by link (`link.rs`). Composing is pure work that ends in a `CopyPlan`; the adapter's
//! `LibraryWriter` makes it permanent in one step. The format and the layout of the copies:
//! `wiki/pages/core/library/joining.md`.

mod error;
mod fragments;
mod link;
mod overlay;
mod plan;
mod template_text;

use std::collections::HashSet;

use super::error::LibraryError;
use super::flatten::flatten;
use super::flattened::Flattened;
use super::paths::check_storable;
use super::store::LibraryStore;

pub use error::CopyError;
pub use link::{compose_link, LinkRequest};
pub use plan::{CopyPlan, NewFragment};

use overlay::LinkingStore;

/// What to copy: the sources in the order they are applied, into a template of a new name.
/// `commit` is the library commit the store is pinned to (`GitLibrary::commit()`); it is recorded
/// in `forked-from` for every source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyRequest {
    pub name: String,
    pub sources: Vec<String>,
    pub commit: String,
}

/// Composes the new template. It flattens the same entries and variables as a template linking
/// the sources in order would (diamonds included once, later sources overriding earlier ones),
/// but owns its fragments: they are copied under `<name>/` so the source cannot change them.
/// Nothing is returned when the name is taken, not canonical, or a source is broken or missing.
pub fn compose_copy(
    store: &dyn LibraryStore,
    request: &CopyRequest,
) -> Result<CopyPlan, CopyError> {
    check_request(store, &request.name, &request.sources)?;
    let flattened = flatten_sources(store, &request.name, &request.sources)?;
    let fragments = fragments::copy_all(store, &request.name, &flattened.entries)?;
    fragments::check_free(store, &fragments)?;
    let manifest = template_text::render(&flattened, request);
    Ok(CopyPlan::new(request, manifest, fragments))
}

/// The refusals every join shares: a name that is not canonical, has a `.git` segment or is
/// taken, no source, a source twice.
fn check_request(
    store: &dyn LibraryStore,
    name: &str,
    sources: &[String],
) -> Result<(), CopyError> {
    check_storable(name).map_err(|problem| LibraryError::InvalidName {
        name: name.to_string(),
        problem,
    })?;
    if store.read_template(name)?.is_some() {
        return Err(CopyError::TemplateExists(name.to_string()));
    }
    check_sources(sources)
}

fn check_sources(sources: &[String]) -> Result<(), CopyError> {
    if sources.is_empty() {
        return Err(CopyError::NoSources);
    }
    let mut seen = HashSet::new();
    match sources.iter().find(|source| !seen.insert(source.as_str())) {
        Some(twice) => Err(CopyError::DuplicateSource(twice.clone())),
        None => Ok(()),
    }
}

/// The new template flattened as if it were stored linking `sources` in order: a missing or
/// broken source and a cycle back to `name` are refused here.
fn flatten_sources(
    store: &dyn LibraryStore,
    name: &str,
    sources: &[String],
) -> Result<Flattened, CopyError> {
    let linking = LinkingStore::new(store, name, sources);
    Ok(flatten(&linking, name)?)
}
