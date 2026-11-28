//! A newer release that would remove a clash, looked up through the versions port, and tried by
//! flattening the whole request again with it (`remedy/trial.rs`): the warning never claims a
//! removal that would not happen (REQ-010 d).

mod trial;

use std::collections::HashMap;

use super::find::Pair;
use super::{Clash, Remedy};
use crate::library::flatten::Listed;
use crate::library::handle::Library;
use crate::library::layer::{Layer, LayerKey};
use crate::library::releases::{Release, Releases, TemplateName};
use crate::library::version::TemplateReference;
use crate::library::LibraryError;

use trial::{Pinned, Trial};

/// What the caller flattened: the library and the templates it lists.
#[derive(Clone, Copy)]
pub(super) struct Request<'a> {
    pub library: Library<'a>,
    pub templates: &'a [Listed],
}

/// The clashes of one flattening, each pair of layers' remedy looked up once: two versions
/// usually share most of their entries, and a lookup flattens the request again per candidate.
pub(super) struct Remedies<'a> {
    request: Request<'a>,
    found: HashMap<(LayerKey, LayerKey), Option<Remedy>>,
}

impl<'a> Remedies<'a> {
    pub fn new(request: Request<'a>) -> Self {
        Self {
            request,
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
        let found = remedy(self.request, pair)?;
        self.found.insert(key, found.clone());
        Ok(found)
    }
}

/// The latest newer release of a linker of the older version that, read in that linker's place,
/// leaves no layer of the older version. Only two versions can be ordered.
fn remedy(request: Request<'_>, pair: &Pair) -> Result<Option<Remedy>, LibraryError> {
    let Some((older, newer)) = by_age(pair.used, pair.replaced) else {
        return Ok(None);
    };
    let wanted = TemplateReference::at(&older.template, newer.version.clone())?;
    for linker in older.reached_by.linkers() {
        let trial = Trial {
            request,
            linker,
            older: older.key(),
            wanted: &wanted,
        };
        if let Some(release) = latest_removing(&trial)? {
            return Ok(Some(Remedy {
                release,
                links: wanted.clone(),
            }));
        }
    }
    Ok(None)
}

/// The latest release of the trial's linker newer than the one read that removes the clash;
/// a linker read without a version has no newer release.
fn latest_removing(trial: &Trial) -> Result<Option<TemplateReference>, LibraryError> {
    let Some(read) = trial.linker.pin.release() else {
        return Ok(None);
    };
    let name = TemplateName::parse(&trial.linker.template)?;
    let listed = Releases::of_template(trial.request.library.releases, &name)?;
    for release in newer_than(&listed, read) {
        let candidate = Pinned {
            reference: name.at(release.version.clone()),
            release,
        };
        if trial.removes_clash(&candidate)? {
            return Ok(Some(candidate.reference));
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
