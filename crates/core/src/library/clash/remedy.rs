//! A newer release that would remove a clash, looked up through the versions port.

use super::find::Pair;
use super::{Clash, Remedy};
use crate::library::layer::Layer;
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{open_release, Release, ReleaseStore, Releases, TemplateName};
use crate::library::version::{TemplateReference, Version};
use crate::library::LibraryError;

/// The clash a pair of layers makes, with its remedy if a release gives one.
pub(super) fn with_remedy(releases: &dyn ReleaseStore, pair: Pair) -> Result<Clash, LibraryError> {
    Ok(Clash {
        template: pair.entry.source.clone(),
        fragment: pair.entry.fragment.clone(),
        target: pair.entry.target.clone(),
        used: pair.used.pin.clone(),
        replaced: pair.replaced.pin.clone(),
        removed_by: remedy(releases, &pair)?,
    })
}

/// The latest release of the older version's linker, newer than the one read, whose links name
/// the template only at the newer version. Only two versions can be ordered, and only a linker
/// read at a release of its own has newer ones.
fn remedy(releases: &dyn ReleaseStore, pair: &Pair) -> Result<Option<Remedy>, LibraryError> {
    let Some((older, newer)) = by_age(pair.used, pair.replaced) else {
        return Ok(None);
    };
    let Some(linker) = &older.linker else {
        return Ok(None);
    };
    let Some(read) = linker.pin.release() else {
        return Ok(None);
    };
    let wanted = TemplateReference::at(&older.template, newer.version.clone())?;
    let name = TemplateName::parse(&linker.template)?;
    let found = latest_linking(releases, &name, read, &wanted)?;
    Ok(found.map(|release| Remedy {
        release,
        links: wanted,
    }))
}

/// The latest release of `name` newer than `read` that links `wanted` only.
fn latest_linking(
    releases: &dyn ReleaseStore,
    name: &TemplateName,
    read: &Release,
    wanted: &TemplateReference,
) -> Result<Option<TemplateReference>, LibraryError> {
    let listed = Releases::of_template(releases, name)?;
    for release in newer_than(&listed, read) {
        let candidate = name.at(release.version.clone());
        if links_only(releases, &candidate, release, wanted)? {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// The layer at the older version, and the release of the newer one; `None` unless both pins are
/// versions.
fn by_age<'l>(first: &'l Layer, second: &'l Layer) -> Option<(&'l Layer, &'l Release)> {
    let (Some(one), Some(other)) = (first.pin.release(), second.pin.release()) else {
        return None;
    };
    // The smaller rank is the newer release.
    match one.rank() < other.rank() {
        true => Some((second, one)),
        false => Some((first, other)),
    }
}

/// The releases ordered before `read`, the latest first.
fn newer_than<'r>(listed: &'r Releases, read: &'r Release) -> impl Iterator<Item = &'r Release> {
    let rank = read.rank();
    let latest_first = listed.latest_first().iter();
    latest_first.take_while(move |release| release.rank() < rank)
}

/// Whether the linker's `template.toml` at `release` links `wanted`'s template, and only at its
/// version. A `template.toml` that does not read is no remedy, never a refusal: the warning
/// only suggests.
fn links_only(
    releases: &dyn ReleaseStore,
    candidate: &TemplateReference,
    release: &Release,
    wanted: &TemplateReference,
) -> Result<bool, LibraryError> {
    let content = open_release(releases, candidate, release)?;
    let Some(text) = content.read_template(candidate.name())? else {
        return Ok(false);
    };
    let Ok(manifest) = Manifest::parse(candidate.name(), &text) else {
        return Ok(false);
    };
    let versions: Vec<Option<Version>> = linked_versions(&manifest, wanted.name()).collect();
    let wanted_version = wanted.version().cloned();
    Ok(!versions.is_empty() && versions.iter().all(|version| *version == wanted_version))
}

/// The version each link of the manifest to `template` names; a link that does not read is
/// not a link to it.
fn linked_versions<'m>(
    manifest: &'m Manifest,
    template: &'m str,
) -> impl Iterator<Item = Option<Version>> + 'm {
    let links = manifest.items.iter().filter_map(|item| match item {
        Item::Link(text) => TemplateReference::parse(text).ok(),
        Item::Fragment(_) => None,
    });
    links
        .filter(move |reference| reference.name() == template)
        .map(|reference| reference.version().cloned())
}
