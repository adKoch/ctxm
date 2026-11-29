//! The released `template.toml`: each link without a version is written as the latest version
//! of the template it names, so the released version never moves (REQ-010 §2.3, l). A link with
//! a version stays as written.

use super::link_text::{write_links, PinnedLink};
use super::links_refused::LinksRefused;
use crate::library::handle::Library;
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{Releases, TemplateName};
use crate::library::version::TemplateReference;

/// The text of `written` with every link without a version written at the latest version of
/// its template; refused, naming the linked template, when the library holds that template and
/// it was never released.
pub(super) fn released_manifest(
    library: Library<'_>,
    template: &TemplateName,
    written: &str,
) -> Result<String, LinksRefused> {
    let manifest = Manifest::parse(template.as_str(), written)?;
    let mut pinned = Vec::new();
    for (entry, linked) in versionless_links(&manifest) {
        if let Some(latest) = latest_of(library, template, &linked)? {
            pinned.push(PinnedLink { entry, latest });
        }
    }
    write_links(template, written, &pinned)
}

/// Each link that names no version, with its entry's place among all entries, counted from 0.
/// A link whose name is refused is left out: it stays as written, and flattening the released
/// template refuses it naming the entry (`check_flattens`).
pub(super) fn versionless_links(manifest: &Manifest) -> Vec<(usize, TemplateReference)> {
    let links = manifest
        .items
        .iter()
        .enumerate()
        .filter_map(|(entry, item)| match item {
            Item::Link(text) => Some((entry, TemplateReference::parse(text).ok()?)),
            Item::Fragment(_) => None,
        });
    links
        .filter(|(_, linked)| linked.version().is_none())
        .collect()
}

/// The linked template at its latest version. `None` for a link to no template of the library,
/// or to the template itself before its first release: it stays as written, and flattening the
/// released template refuses it as it is refused now (no such template, a cycle).
fn latest_of(
    library: Library<'_>,
    template: &TemplateName,
    linked: &TemplateReference,
) -> Result<Option<TemplateReference>, LinksRefused> {
    let listed = Releases::of_template(library.releases, &TemplateName::parse(linked.name())?)?;
    let Some(latest) = listed.latest() else {
        return check_unreleased(library, template, linked).map(|()| None);
    };
    let version = latest.version.clone();
    Ok(Some(TemplateReference::at(linked.name(), version)?))
}

/// Refuses a link to another template the library holds that was never released (D6): the
/// released text has no version to write, and releasing that template first gives it one.
fn check_unreleased(
    library: Library<'_>,
    template: &TemplateName,
    linked: &TemplateReference,
) -> Result<(), LinksRefused> {
    let another = linked.name() != template.as_str();
    if another && library.store.read_template(linked.name())?.is_some() {
        return Err(LinksRefused::Unreleased {
            template: template.to_string(),
            linked: linked.name().to_string(),
        });
    }
    Ok(())
}
