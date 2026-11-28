//! Whether one candidate release removes a clash: it links the template only at the newer
//! version, and the whole request, flattened again with it read in the linker's place wherever
//! the project can change the link, reads no layer of the older version.

use super::Request;
use crate::library::flatten::{layers_replacing, Replacement};
use crate::library::layer::{Layer, LayerKey, Linker};
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{open_release, Release, ReleaseStore};
use crate::library::version::{TemplateReference, Version};
use crate::library::LibraryError;

/// A template reference with the release it names.
pub(super) struct Pinned<'r> {
    pub reference: TemplateReference,
    pub release: &'r Release,
}

/// One linker of the older layer, tried against its newer releases.
pub(super) struct Trial<'t> {
    pub request: Request<'t>,
    pub linker: &'t Linker,
    pub older: LayerKey,
    /// The template at the newer version (`coding@3.0`).
    pub wanted: &'t TemplateReference,
}

impl Trial<'_> {
    pub fn removes_clash(&self, candidate: &Pinned) -> Result<bool, LibraryError> {
        let releases = self.request.library.releases;
        Ok(links_only(releases, candidate, self.wanted)?
            && self.leaves_no_older(&candidate.reference)?)
    }

    /// Whether the request, flattened with `candidate` in the linker's place where the project
    /// can change the link, reads no layer of the older version. A link inside a release stays,
    /// so a linker reached there keeps the older layer. A request that does not flatten so is
    /// no remedy.
    fn leaves_no_older(&self, candidate: &TemplateReference) -> Result<bool, LibraryError> {
        let replacement = Replacement {
            layer: self.linker.key(),
            by: candidate.clone(),
        };
        let (library, templates) = (self.request.library, self.request.templates);
        let Some(layers) = unless_store_failed(layers_replacing(library, templates, replacement))?
        else {
            return Ok(false);
        };
        Ok(layers.iter().all(|layer| layer.key() != self.older))
    }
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

/// A refusal of the flattening as `None`; a store that failed stays an error.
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
