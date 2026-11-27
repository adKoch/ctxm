//! Every template of the library with its releases, read once: the store lists a template's
//! releases by walking its tags, so each warning reads from these and never asks again.

use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::releases::{Releases, TemplateName};

pub(super) struct ReleasedTemplate {
    pub name: TemplateName,
    pub releases: Releases,
}

/// The library's templates in the store's order (sorted), each with its releases.
pub(super) fn read_all(library: Library<'_>) -> Result<Vec<ReleasedTemplate>, LibraryError> {
    let mut templates = Vec::new();
    for name in library.store.list_templates()? {
        let name = TemplateName::parse(&name)?;
        let releases = Releases::of_template(library.releases, &name)?;
        templates.push(ReleasedTemplate { name, releases });
    }
    Ok(templates)
}

/// The template the library holds under exactly this name.
pub(super) fn find<'a>(
    templates: &'a [ReleasedTemplate],
    name: &str,
) -> Option<&'a ReleasedTemplate> {
    templates
        .iter()
        .find(|template| template.name.as_str() == name)
}

impl ReleasedTemplate {
    pub(super) fn name(&self) -> &str {
        self.name.as_str()
    }
}
