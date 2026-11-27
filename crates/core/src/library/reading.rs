//! Which state of the library a template and its entries are read from (REQ-010 §3: a released
//! version never changes when the library is edited). A link with a version is read as the
//! library was at that release, and so is everything the template it names brings, its links
//! without a version included; a link without a version is read where the template linking it
//! was read, so a template named by the caller and its plain links are read as the library is
//! now. The page: `wiki/pages/core/library/templates/versioned-links.md`.

use super::handle::Library;
use super::releases::{open_release, Release, ReleaseStore, Releases};
use super::store::{LibraryStore, StoreError};
use super::version::TemplateReference;

/// Where a flattened entry's fragment is read: its bytes, its executable mark and a directory
/// fragment's files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadAt {
    /// The library as it is now: unreleased work, and the project's own layer, whose content
    /// the draft holds.
    Now,
    /// The library as it was at `release`, the release of the version `reference` names: the
    /// link that brought the entry, or brought the template that did.
    Release {
        reference: TemplateReference,
        release: Release,
    },
}

impl ReadAt {
    /// The content an entry recorded here is read from. A release whose commit the library no
    /// longer holds is the store's error, never the library as it is now.
    pub(crate) fn open<'a>(&self, library: Library<'a>) -> Result<Content<'a>, StoreError> {
        match self {
            Self::Now => Ok(Content::Now(library.store)),
            Self::Release { reference, release } => {
                open_release(library.releases, reference, release).map(Content::Released)
            }
        }
    }
}

/// The library's content at one state, open while it is read.
pub(crate) enum Content<'a> {
    Now(&'a dyn LibraryStore),
    Released(Box<dyn LibraryStore + 'a>),
}

impl Content<'_> {
    pub(crate) fn store(&self) -> &dyn LibraryStore {
        match self {
            Self::Now(store) => *store,
            Self::Released(store) => store.as_ref(),
        }
    }
}

/// A state of the library a walk reads templates from: its content, and where the entries read
/// there are read again (`ReadAt`).
#[derive(Clone, Copy)]
pub(crate) struct Reading<'a> {
    pub content: &'a dyn LibraryStore,
    pub at: &'a ReadAt,
}

impl<'a> Reading<'a> {
    /// The library as it is now.
    pub(crate) fn now(store: &'a dyn LibraryStore) -> Self {
        Self {
            content: store,
            at: &ReadAt::Now,
        }
    }
}

/// Where the template a link names is read, open while the walk is inside it.
pub(crate) enum LinkedReading<'a> {
    /// The link names no version: where the linking template was read.
    Linker(Reading<'a>),
    /// At the release the link's version names.
    Release {
        content: Box<dyn LibraryStore + 'a>,
        at: ReadAt,
    },
}

impl LinkedReading<'_> {
    pub(crate) fn reading(&self) -> Reading<'_> {
        match self {
            Self::Linker(reading) => *reading,
            Self::Release { content, at } => Reading {
                content: content.as_ref(),
                at,
            },
        }
    }
}

/// Opens where the template `reference` names is read, for a link in a template read at
/// `linker`; `None` when the template has no release of the version the link names.
pub(crate) fn open_link<'a>(
    releases: &'a dyn ReleaseStore,
    reference: &TemplateReference,
    linker: Reading<'a>,
) -> Result<Option<LinkedReading<'a>>, StoreError> {
    let Some(version) = reference.version() else {
        return Ok(Some(LinkedReading::Linker(linker)));
    };
    let released = Releases::read(releases, reference)?;
    let Some(release) = released.find(version) else {
        return Ok(None);
    };
    let content = open_release(releases, reference, release)?;
    let at = ReadAt::Release {
        reference: reference.clone(),
        release: release.clone(),
    };
    Ok(Some(LinkedReading::Release { content, at }))
}
