//! The links of a template, as the project pinned it, that name a version which is not the
//! latest of the linked template. A link without a version follows the latest, and a link to a
//! version the library lacks is flattening's refusal; neither is warned about here.

use super::ProjectWarning;
use crate::library::{
    Item, Library, LibraryError, Listed, Manifest, ReleaseRank, Releases, TemplateName,
    TemplateReference,
};

/// An older link with where its version stands, so the nearest the latest comes first.
type Ranked = (ReleaseRank, ProjectWarning);

/// The warnings of `template`'s versioned links, by linked template and then the version
/// nearest the latest first, each once.
pub(super) fn warnings_of(
    library: Library<'_>,
    template: &Listed,
) -> Result<Vec<ProjectWarning>, LibraryError> {
    let mut found: Vec<Ranked> = Vec::new();
    for link in versioned_links(library, template)? {
        found.extend(older_than_latest(library, template, &link)?);
    }
    found.sort_by_cached_key(|(rank, warning)| (linked_of(warning), rank.clone()));
    found.dedup();
    Ok(found.into_iter().map(|(_, warning)| warning).collect())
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
    template: &Listed,
    link: &TemplateReference,
) -> Result<Option<Ranked>, LibraryError> {
    let releases = Releases::of_template(library.releases, &TemplateName::parse(link.name())?)?;
    let (Some(version), Some(latest)) = (link.version(), releases.latest()) else {
        return Ok(None);
    };
    let Some(links) = releases.find(version) else {
        return Ok(None);
    };
    let older = ProjectWarning::LinksOlder {
        template: template.name.clone(),
        linked: link.name().to_string(),
        links: links.version.clone(),
        latest: latest.version.clone(),
    };
    Ok((links != latest).then(|| (links.rank(), older)))
}

fn linked_of(warning: &ProjectWarning) -> String {
    match warning {
        ProjectWarning::LinksOlder { linked, .. } => linked.clone(),
        _ => String::new(),
    }
}
