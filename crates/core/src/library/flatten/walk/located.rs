//! Where the walk reads a linked template, and the one replacement a clash remedy's trial asks
//! for (`clash/remedy/trial.rs`). Flattening itself sets no replacement.

use super::super::named::{unknown_version, Named};
use super::super::Part;
use super::Walk;
use crate::library::error::LibraryError;
use crate::library::layer::{LayerKey, Linker};
use crate::library::reading::{locate_link, open_linked, ReadFrom, Reading};
use crate::library::version::TemplateReference;

/// One layer read as another release wherever a place the project can change links it: a
/// template the caller names, or one read now. A link inside a release keeps what it reads.
#[derive(Debug, Clone)]
pub(crate) struct Replacement {
    pub layer: LayerKey,
    pub by: TemplateReference,
}

impl Replacement {
    fn applies(&self, name: &str, from: &ReadFrom, outer: &ReadFrom) -> bool {
        *outer == ReadFrom::Now && LayerKey::of(name, from) == self.layer
    }
}

/// The template a link names, after any replacement, and where it is read.
struct Located {
    reference: TemplateReference,
    from: ReadFrom,
}

impl Walk<'_> {
    /// The template `reference` names, for a link in a template read at `outer`. The version is
    /// looked up before the cycle and diamond checks, as the lineage looks it up (`locate_link`),
    /// and the release is opened only for a template the walk goes into.
    pub(super) fn include_located(
        &mut self,
        reference: &TemplateReference,
        linker: Option<Linker>,
        outer: Reading<'_>,
    ) -> Result<Part, LibraryError> {
        let Located { reference, from } = self.located(reference, linker.as_ref(), outer.from)?;
        if !self.enters(reference.name(), &from)? {
            self.record_reach(reference.name(), &from, linker);
            return Ok(Part::default());
        }
        let opened = open_linked(self.library, from, outer)?;
        let written = reference.to_string();
        let named = Named {
            name: reference.name(),
            written: &written,
            linker,
        };
        self.include(named, opened.reading())
    }

    fn located(
        &self,
        reference: &TemplateReference,
        linker: Option<&Linker>,
        outer: &ReadFrom,
    ) -> Result<Located, LibraryError> {
        let from = self.release_of(reference, linker, outer)?;
        let replacement = self.replacement.as_ref();
        match replacement.filter(|replacing| replacing.applies(reference.name(), &from, outer)) {
            Some(replacing) => Ok(Located {
                from: self.release_of(&replacing.by, linker, outer)?,
                reference: replacing.by.clone(),
            }),
            None => Ok(Located {
                reference: reference.clone(),
                from,
            }),
        }
    }

    /// Where a link in a template read at `outer` reads `reference`; a version with no release
    /// is refused.
    fn release_of(
        &self,
        reference: &TemplateReference,
        linker: Option<&Linker>,
        outer: &ReadFrom,
    ) -> Result<ReadFrom, LibraryError> {
        let located = locate_link(self.library.releases, reference, outer)?;
        located.ok_or_else(|| unknown_version(reference, linker))
    }
}
