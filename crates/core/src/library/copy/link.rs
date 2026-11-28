//! Join by link (ADR-003): a new template whose `template.toml` links its sources in order, so it
//! follows their updates. It owns no fragment; the plan is stored like a copy's.

use super::{check_request, flatten_sources, CopyError, CopyPlan};
use crate::library::toml_text::toml_string;
use crate::library::Library;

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
pub fn compose_link(library: Library<'_>, request: &LinkRequest) -> Result<CopyPlan, CopyError> {
    check_request(library.store, &request.name, &request.sources)?;
    flatten_sources(library, &request.name, &request.sources)?;
    let manifest = links_to(&request.sources);
    Ok(CopyPlan::linked(&request.name, &request.sources, manifest))
}

/// `template.toml` text with one link per source. A source name is written as a TOML string, so
/// no name can add keys or entries. A template composed by link is stored with exactly this text.
pub(super) fn links_to(sources: &[String]) -> String {
    let mut text = String::new();
    for source in sources {
        text.push_str("[[entry]]\nlink = ");
        text.push_str(&toml_string(source));
        text.push('\n');
    }
    text
}
