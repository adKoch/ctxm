//! A newer release that would remove a clash, looked up through the versions port, and checked
//! by reading what it brings: the warning never claims a removal that would not happen.

use std::collections::HashMap;

use super::find::Pair;
use super::{Clash, Remedy};
use crate::library::flatten::layers_at;
use crate::library::handle::Library;
use crate::library::layer::{Layer, LayerKey, Linker};
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{open_release, Release, ReleaseStore, Releases, TemplateName};
use crate::library::version::{TemplateReference, Version};
use crate::library::LibraryError;

/// The clashes of one flattening, each pair of layers' remedy looked up once: two versions
/// usually share most of their entries, and a lookup opens every newer release of the linker.
pub(super) struct Remedies<'a> {
    library: Library<'a>,
    found: HashMap<(LayerKey, LayerKey), Option<Remedy>>,
}

/// A template reference with the release it names.
struct Pinned<'r> {
    reference: TemplateReference,
    release: &'r Release,
}

impl<'a> Remedies<'a> {
    pub fn new(library: Library<'a>) -> Self {
        Self {
            library,
            found: HashMap::new(),
        }
    }

    /// The clash a pair of layers makes, with its remedy if a release gives one.
    pub fn clash_of(&mut self, pair: Pair) -> Result<Clash, LibraryError> {
        Ok(Clash {
            template: pair.entry.source.clone(),
            fragment: pair.entry.fragment.clone(),
            target: pair.entry.target.clone(),
            used: pair.used.pin.clone(),
            replaced: pair.replaced.pin.clone(),
            removed_by: self.cached_remedy(&pair)?,
        })
    }

    /// The pair's remedy, looked up the first time the pair of layers is met and kept.
    fn cached_remedy(&mut self, pair: &Pair) -> Result<Option<Remedy>, LibraryError> {
        let key = (pair.replaced.key(), pair.used.key());
        if let Some(known) = self.found.get(&key) {
            return Ok(known.clone());
        }
        let found = remedy(self.library, pair)?;
        self.found.insert(key, found.clone());
        Ok(found)
    }
}

/// The latest release of the older version's linker, newer than the one read, that would leave
/// only the newer layer. Only two versions can be ordered; only a layer one linker alone brings
/// in goes away with it, and only a linker read at a release of its own has newer ones.
fn remedy(library: Library<'_>, pair: &Pair) -> Result<Option<Remedy>, LibraryError> {
    let Some((older, newer)) = by_age(pair.used, pair.replaced) else {
        return Ok(None);
    };
    let Some(linker) = older.sole_linker() else {
        return Ok(None);
    };
    let wanted = Pinned {
        reference: TemplateReference::at(&older.template, newer.version.clone())?,
        release: newer,
    };
    let found = latest_removing(library, linker, &wanted)?;
    Ok(found.map(|release| Remedy {
        release,
        links: wanted.reference,
    }))
}

/// The latest release of the linker newer than the one read that would remove the clash.
fn latest_removing(
    library: Library<'_>,
    linker: &Linker,
    wanted: &Pinned,
) -> Result<Option<TemplateReference>, LibraryError> {
    let Some(read) = linker.pin.release() else {
        return Ok(None);
    };
    let name = TemplateName::parse(&linker.template)?;
    let listed = Releases::of_template(library.releases, &name)?;
    for release in newer_than(&listed, read) {
        let candidate = Pinned {
            reference: name.at(release.version.clone()),
            release,
        };
        if removes_clash(library, &candidate, wanted)? {
            return Ok(Some(candidate.reference));
        }
    }
    Ok(None)
}

/// Whether reading `candidate` in the linker's place leaves only the newer layer: it links the
/// template only at the newer version, and nothing it brings reads the template elsewhere.
fn removes_clash(
    library: Library<'_>,
    candidate: &Pinned,
    wanted: &Pinned,
) -> Result<bool, LibraryError> {
    Ok(links_only(library.releases, candidate, &wanted.reference)?
        && reaches_only(library, &candidate.reference, wanted)?)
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

/// Whether the candidate's `template.toml` links `wanted`'s template, and only at its version.
/// A `template.toml` that does not read is no remedy, never a refusal: the warning only
/// suggests.
fn links_only(
    releases: &dyn ReleaseStore,
    candidate: &Pinned,
    wanted: &TemplateReference,
) -> Result<bool, LibraryError> {
    let content = open_release(releases, &candidate.reference, candidate.release)?;
    let name = candidate.reference.name();
    let Some(text) = content.read_template(name)? else {
        return Ok(false);
    };
    let Ok(manifest) = Manifest::parse(name, &text) else {
        return Ok(false);
    };
    let versions: Vec<Option<Version>> = linked_versions(&manifest, wanted.name()).collect();
    let wanted_version = wanted.version().cloned();
    Ok(!versions.is_empty() && versions.iter().all(|version| *version == wanted_version))
}

/// Whether everything `candidate` brings reads `wanted`'s template only at its release's commit,
/// as one layer with the newer one. A release that does not flatten is no remedy.
fn reaches_only(
    library: Library<'_>,
    candidate: &TemplateReference,
    wanted: &Pinned,
) -> Result<bool, LibraryError> {
    let Some(layers) = unless_store_failed(layers_at(library, candidate))? else {
        return Ok(false);
    };
    let commit = Some(wanted.release.commit.as_str());
    let mut of_template = layers
        .iter()
        .filter(|layer| layer.template == wanted.reference.name());
    Ok(of_template.all(|layer| layer.pin.commit() == commit))
}

/// A refusal of the candidate's own content as `None`; a store that failed stays an error.
fn unless_store_failed(
    read: Result<Vec<Layer>, LibraryError>,
) -> Result<Option<Vec<Layer>>, LibraryError> {
    match read {
        Ok(layers) => Ok(Some(layers)),
        Err(LibraryError::Store(problem)) => Err(LibraryError::Store(problem)),
        Err(_) => Ok(None),
    }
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
