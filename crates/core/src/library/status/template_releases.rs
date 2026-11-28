//! Every template of the library with its releases, read once for the whole status. Where this
//! list cannot answer, the status asks the versions port again: for each link without a version,
//! when it asks whether a template changed (`release_plan::changed_since`), and for a linked
//! template the library no longer holds. Every such question is answered from the one listing
//! `library_warnings` put in front of the store (`releases/listed_once.rs`).

use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::releases::{Releases, TemplateName};

/// A template of the library and its releases, none for a template never released.
pub(super) struct TemplateReleases {
    pub name: TemplateName,
    pub releases: Releases,
}

/// The library's templates in the store's order (sorted), each with its releases.
pub(super) fn read_all(library: Library<'_>) -> Result<Vec<TemplateReleases>, LibraryError> {
    let mut templates = Vec::new();
    for name in library.store.list_templates()? {
        let name = TemplateName::parse(&name)?;
        let releases = Releases::of_template(library.releases, &name)?;
        templates.push(TemplateReleases { name, releases });
    }
    Ok(templates)
}

/// The template the library holds under exactly this name.
pub(super) fn find<'a>(
    templates: &'a [TemplateReleases],
    name: &str,
) -> Option<&'a TemplateReleases> {
    templates
        .iter()
        .find(|template| template.name.as_str() == name)
}
