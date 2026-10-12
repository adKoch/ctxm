//! Join by link (ADR-003): a new template whose `template.toml` links its sources in order, so it
//! follows their updates. It owns no fragment; the plan is stored like a copy's.

use super::overlay::links_to;
use super::{check_request, flatten_sources, CopyError, CopyPlan};
use crate::library::LibraryStore;

/// What to link: the sources in the order they are applied, into a template of a new name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRequest {
    pub name: String,
    pub sources: Vec<String>,
}

/// Composes the new template: one `link` entry per source, in order. It is flattened before
/// anything is returned, so it is refused, as `compose_copy` refuses it, when the name is taken
/// or not canonical, there is no source or one twice, a source is missing or broken, or a source
/// links back to the new name (a cycle).
pub fn compose_link(
    store: &dyn LibraryStore,
    request: &LinkRequest,
) -> Result<CopyPlan, CopyError> {
    check_request(store, &request.name, &request.sources)?;
    flatten_sources(store, &request.name, &request.sources)?;
    let manifest = links_to(&request.sources);
    Ok(CopyPlan::linked(&request.name, &request.sources, manifest))
}
