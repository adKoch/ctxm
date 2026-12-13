//! The links of a template that name a version which is not the latest of the linked template.
//! A link without a version follows the latest, a link to a version the library lacks is
//! flattening's refusal, and neither is warned about here. A linked template the library no
//! longer holds still has its releases, which flatten from the release (`links/README.md`).

use std::borrow::Cow;

use super::template_releases::{find, TemplateReleases};
use super::LibraryWarning;
use crate::library::entry::EntryChecker;
use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::manifest::{Item, Manifest};
use crate::library::reading::Reading;
use crate::library::releases::{Release, Releases, TemplateName};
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
pub(super) fn warnings_of(
    library: Library<'_>,
    template: &TemplateReleases,
    templates: &[TemplateReleases],
) -> Result<Vec<LibraryWarning>, LibraryError> {
    let mut older = Vec::new();
    for link in links_of(library, template)? {
        if let Some(version) = link.version() {
            let releases = releases_of(library, &link, templates)?;
            older.extend(older_than_latest(&link, version, &releases));
        }
    }
    older.sort_by_cached_key(|link| (link.linked.clone(), link.links.rank()));
    older.dedup();
    Ok(older.into_iter().map(|link| warn(template, link)).collect())
}

fn links_of(
    library: Library<'_>,
    template: &TemplateReleases,
) -> Result<Vec<TemplateReference>, LibraryError> {
    let name = template.name.as_str();
    let Some(written) = library.store.read_template(name)? else {
        return Ok(Vec::new());
    };
    let manifest = Manifest::parse(name, &written)?;
    let checker = EntryChecker {
        reading: Reading::now(library.store),
        template: name,
        format: manifest.format,
    };
    let mut links = Vec::new();
    for (number, item) in manifest.items.iter().enumerate() {
        if let Item::Link(text) = item {
            links.push(checker.link(&item.label(number + 1), text)?);
        }
    }
    Ok(links)
}

/// The linked template's releases: from the list when the library holds it, else listed from
/// the store, so a template released and then removed or renamed is still compared.
fn releases_of<'a>(
    library: Library<'_>,
    link: &TemplateReference,
    templates: &'a [TemplateReleases],
) -> Result<Cow<'a, Releases>, LibraryError> {
    if let Some(linked) = find(templates, link.name()) {
        return Ok(Cow::Borrowed(&linked.releases));
    }
    let name = TemplateName::of_reference(link);
    Ok(Cow::Owned(Releases::of_template(library.releases, &name)?))
}

fn older_than_latest(
    link: &TemplateReference,
    version: &Version,
    releases: &Releases,
) -> Option<OlderLink> {
    let links = releases.find(version)?;
    let latest = releases.latest()?;
    (links != latest).then(|| OlderLink {
        linked: link.name().to_string(),
        links: links.clone(),
        latest: latest.version.clone(),
    })
}

fn warn(template: &TemplateReleases, link: OlderLink) -> LibraryWarning {
    LibraryWarning::LinksOlder {
        template: template.name.to_string(),
        linked: link.linked,
        links: link.links.version,
        latest: link.latest,
    }
}
