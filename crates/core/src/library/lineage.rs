//! What a template inherits from (REQ-006): the templates it links, directly or through another
//! template, and the sources it was forked from. Read from the `template.toml`s as they are, never
//! failing on a broken link: the first problem met is kept beside what could be read. A link with
//! a version is followed as at that release, as flattening reads it (`reading.rs`).

mod forks;
mod walk;

use super::error::LibraryError;
use super::manifest::Manifest;
use super::{Library, StoreError};

use forks::forks;
use walk::Walk;

/// The templates one template inherits from: its direct links in their order, then the
/// templates reached through them (each once, depth first), then its forked-from sources in copy
/// order. `problem` is the first broken link, cycle or unreadable linked template met, as
/// flattening would report it; the walk goes on past it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineage {
    pub ancestors: Vec<Ancestor>,
    pub problem: Option<LibraryError>,
}

/// A template the lineage lists, by its name: a link at a version lists the template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ancestor {
    pub template: String,
    pub kind: AncestorKind,
    /// Whether the library holds a template of this name now.
    pub in_library: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AncestorKind {
    /// Linked by the template itself; a template also reached through another link stays direct
    /// (REQ-006 §2a.3).
    Direct,
    /// Reached through links; `via` is the template whose link reaches it first (REQ-006 §2a.2).
    Indirect { via: String },
    /// A join-by-copy source (`forked-from`); `commit` is `None` when the entry has no `@`.
    Forked { commit: Option<String> },
}

/// The lineage of `template`, whose parsed `template.toml` is `manifest`. Only a store that
/// cannot answer is an error.
pub fn lineage(
    library: Library<'_>,
    template: &str,
    manifest: &Manifest,
) -> Result<Lineage, StoreError> {
    let mut lineage = Walk::links_of(library, template, manifest)?;
    lineage.ancestors.extend(forks(library.store, manifest)?);
    Ok(lineage)
}
