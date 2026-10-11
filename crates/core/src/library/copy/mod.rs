//! Join by copy (ADR-003): a new template made of copies of existing ones. Composing is pure work
//! that ends in a `CopyPlan`; the adapter's `LibraryWriter` makes it permanent in one step.
//! The format and the layout of the copies: `wiki/pages/core/library/joining.md`.

mod error;
mod fragments;
mod overlay;
mod plan;
mod template_text;

use std::collections::HashSet;

use super::error::LibraryError;
use super::flatten::flatten;
use super::flattened::Flattened;
use super::paths::check_relative;
use super::store::LibraryStore;

pub use error::CopyError;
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
    check_request(store, request)?;
    let flattened = flatten_sources(store, request)?;
    let fragments = fragments::copy_all(store, &request.name, &flattened.entries)?;
    fragments::check_free(store, &fragments)?;
    let manifest = template_text::render(&flattened, request);
    Ok(CopyPlan::new(request, manifest, fragments))
}

fn check_request(store: &dyn LibraryStore, request: &CopyRequest) -> Result<(), CopyError> {
    check_relative(&request.name).map_err(|problem| LibraryError::InvalidName {
        name: request.name.clone(),
        problem,
    })?;
    if store.read_template(&request.name)?.is_some() {
        return Err(CopyError::TemplateExists(request.name.clone()));
    }
    check_sources(&request.sources)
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

fn flatten_sources(
    store: &dyn LibraryStore,
    request: &CopyRequest,
) -> Result<Flattened, CopyError> {
    let linking = LinkingStore::new(store, &request.name, &request.sources);
    Ok(flatten(&linking, &request.name)?)
}
