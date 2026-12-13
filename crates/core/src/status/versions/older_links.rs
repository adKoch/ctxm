//! The links of a template, as the project pinned it, that name a version which is not the
//! latest of the linked template. A link without a version is read where its linker is read,
//! so it has no version of its own to compare, and a link to a version the library lacks is
//! flattening's refusal; neither is warned about here.

use super::ProjectWarning;
use crate::library::{
    Item, Library, LibraryError, Listed, Manifest, ReleaseRank, Releases, TemplateName,
    TemplateReference,
};

/// An older link's warning, with what orders it: the linked template, then the version nearest
/// the latest first.
struct OlderLink {
    linked: String,
    rank: ReleaseRank,
    warning: ProjectWarning,
}

impl OlderLink {
    fn order(&self) -> (&str, &ReleaseRank) {
        (&self.linked, &self.rank)
    }
}

/// The warnings of `template`'s versioned links, by linked template and then the version
/// nearest the latest first, each once.
pub(super) fn warnings_of(
    library: Library<'_>,
    template: &Listed,
    label: &str,
) -> Result<Vec<ProjectWarning>, LibraryError> {
    let mut found: Vec<OlderLink> = Vec::new();
    for link in versioned_links(library, template)? {
        found.extend(older_than_latest(library, label, &link)?);
    }
    found.sort_by(|one, other| one.order().cmp(&other.order()));
    found.dedup_by(|one, other| one.warning == other.warning);
    Ok(found.into_iter().map(|older| older.warning).collect())
}

/// The links of the template as it is read, those naming a version; a link that does not read
/// is flattening's refusal, not a link here.
fn versioned_links(
    library: Library<'_>,
    template: &Listed,
) -> Result<Vec<TemplateReference>, LibraryError> {
    let content = template.from.open(library)?;
    let Some(text) = content.store().read_template(&template.name)? else {
        return Ok(Vec::new());
    };
    let manifest = Manifest::parse(&template.name, &text)?;
    let links = manifest.items.iter().filter_map(|item| match item {
        Item::Link(text) => TemplateReference::parse(text).ok(),
        Item::Fragment(_) => None,
    });
    Ok(links.filter(|link| link.version().is_some()).collect())
}

fn older_than_latest(
    library: Library<'_>,
    label: &str,
    link: &TemplateReference,
) -> Result<Option<OlderLink>, LibraryError> {
    let releases = Releases::of_template(library.releases, &TemplateName::of_reference(link))?;
    let (Some(version), Some(latest)) = (link.version(), releases.latest()) else {
        return Ok(None);
    };
    let Some(links) = releases.find(version) else {
        return Ok(None);
    };
    let warning = ProjectWarning::LinksOlder {
        template: label.to_string(),
        linked: link.name().to_string(),
        links: links.version.clone(),
        latest: latest.version.clone(),
    };
    Ok((links != latest).then(|| OlderLink {
        linked: link.name().to_string(),
        rank: links.rank(),
        warning,
    }))
}
