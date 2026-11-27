//! The released `template.toml`: each link without a version is written as the latest version
//! of the template it names, so the released version never moves (REQ-010 §2.3, l). A link with
//! a version stays as written.

use super::link_text::{write_links, PinnedLink};
use super::ReleasePlanError;
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{ReleaseStore, Releases, TemplateName};
use crate::library::version::TemplateReference;

/// The text of `written` with every link without a version written at the latest version of
/// its template; refused, naming the linked template, when that template was never released.
pub(super) fn released_manifest(
    releases: &dyn ReleaseStore,
    template: &TemplateName,
    written: &str,
) -> Result<String, ReleasePlanError> {
    let manifest = Manifest::parse(template.as_str(), written)?;
    let mut pinned = Vec::new();
    for (entry, linked) in versionless_links(&manifest) {
        let latest = latest_of(releases, template, &linked)?;
        pinned.push(PinnedLink { entry, latest });
    }
    Ok(write_links(template, written, &pinned)?)
}

/// Each link that names no version, with its entry's place among all entries, counted from 0.
/// A link whose name is refused is left out: it stays as written, and flattening the released
/// template refuses it naming the entry (`overlay::check_flattens`).
fn versionless_links(manifest: &Manifest) -> Vec<(usize, TemplateReference)> {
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

/// The linked template at its latest version.
fn latest_of(
    releases: &dyn ReleaseStore,
    template: &TemplateName,
    linked: &TemplateReference,
) -> Result<TemplateReference, ReleasePlanError> {
    let listed = Releases::read(releases, linked)?;
    let Some(latest) = listed.latest() else {
        return Err(ReleasePlanError::UnreleasedLink {
            template: template.to_string(),
            linked: linked.name().to_string(),
        });
    };
    Ok(TemplateReference::at(
        linked.name(),
        latest.version.clone(),
    )?)
}
