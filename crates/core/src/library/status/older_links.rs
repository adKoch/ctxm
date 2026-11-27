//! The links of a template that name a version which is not the latest of the linked template.
//! A link without a version follows the latest, a link to a version the library lacks is
//! flattening's refusal, and neither is warned about here.

use super::released::{find, ReleasedTemplate};
use super::LibraryWarning;
use crate::library::entry::EntryChecker;
use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::manifest::{Item, Manifest};
use crate::library::reading::Reading;
use crate::library::releases::Release;
use crate::library::version::{TemplateReference, Version};

/// A link to a release that is not the latest of its template.
#[derive(PartialEq)]
struct OlderLink {
    linked: String,
    links: Release,
    latest: Version,
}

/// The template's links to older versions, by linked template and then latest version first,
/// each once.
pub(super) fn of(
    library: Library<'_>,
    template: &ReleasedTemplate,
    templates: &[ReleasedTemplate],
) -> Result<Vec<LibraryWarning>, LibraryError> {
    let mut older = Vec::new();
    for link in links_of(library, template)? {
        older.extend(older_than_latest(&link, templates));
    }
    older.sort_by_cached_key(|link| (link.linked.clone(), link.links.rank()));
    older.dedup();
    Ok(older.into_iter().map(|link| warn(template, link)).collect())
}

fn links_of(
    library: Library<'_>,
    template: &ReleasedTemplate,
) -> Result<Vec<TemplateReference>, LibraryError> {
    let Some(written) = library.store.read_template(template.name())? else {
        return Ok(Vec::new());
    };
    let manifest = Manifest::parse(template.name(), &written)?;
    let checker = EntryChecker {
        reading: Reading::now(library.store),
        template: template.name(),
    };
    let mut links = Vec::new();
    for (number, item) in manifest.items.iter().enumerate() {
        if let Item::Link(text) = item {
            links.push(checker.link(&item.label(number + 1), text)?);
        }
    }
    Ok(links)
}

fn older_than_latest(
    link: &TemplateReference,
    templates: &[ReleasedTemplate],
) -> Option<OlderLink> {
    let linked = find(templates, link.name())?;
    let links = linked.releases.find(link.version()?)?;
    let latest = linked.releases.latest()?;
    (links != latest).then(|| OlderLink {
        linked: link.name().to_string(),
        links: links.clone(),
        latest: latest.version.clone(),
    })
}

fn warn(template: &ReleasedTemplate, link: OlderLink) -> LibraryWarning {
    LibraryWarning::LinksOlder {
        template: template.name.to_string(),
        linked: link.linked,
        links: link.links.version,
        latest: link.latest,
    }
}
