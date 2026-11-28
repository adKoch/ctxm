//! Which state of the library a template and its entries are read from (REQ-010 §3: a released
//! version never changes when the library is edited). A link with a version is read as the
//! library was at that release, and so is everything the template it names brings, its links
//! without a version included; a link without a version is read where the template linking it
//! was read, so a template named by the caller and its plain links are read as the library is
//! now. The page: `wiki/pages/core/library/versions/links/README.md`.

use super::error::LibraryError;
use super::handle::Library;
use super::releases::{find_release, open_commit_pinned, open_release, Release, ReleaseStore};
use super::store::{LibraryStore, StoreError};
use super::version::{TemplateReference, Version};

/// Where a flattened entry's fragment is read: its bytes, its executable mark and a directory
/// fragment's files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadFrom {
    /// The library as it is now: unreleased work, and the project's own layer, whose content
    /// the draft holds.
    Now,
    /// The library as it was at `release`, the release of the version `reference` names: the
    /// link that brought the entry, or brought the template that did.
    Release {
        reference: TemplateReference,
        release: Release,
    },
    /// The library as it was at a commit a project pinned a template to, whatever released it.
    Commit(String),
}

impl ReadFrom {
    /// Where a template pinned to `version` is read: the release of that version, as a link
    /// with it reads. A version the template has no release of is refused (`UnknownVersion`,
    /// linked from no template).
    pub fn at_version(
        releases: &dyn ReleaseStore,
        template: &str,
        version: &Version,
    ) -> Result<Self, LibraryError> {
        let reference = TemplateReference::at(template, version.clone())?;
        match find_release(releases, &reference)? {
            Some(release) => Ok(Self::Release { reference, release }),
            None => Err(LibraryError::UnknownVersion {
                reference,
                linked_from: None,
            }),
        }
    }

    /// The content an entry recorded here is read from. A release whose commit the library no
    /// longer holds is the store's error, never the library as it is now.
    pub(crate) fn open<'a>(&self, library: Library<'a>) -> Result<Content<'a>, StoreError> {
        match self {
            Self::Now => Ok(Content::Held(library.store)),
            Self::Release { reference, release } => {
                open_release(library.releases, reference, release).map(Content::Opened)
            }
            Self::Commit(commit) => {
                open_commit_pinned(library.releases, commit).map(Content::Opened)
            }
        }
    }
}

/// The library's content at one state, open while it is read: a store the caller holds, or
/// one opened at a release for this reader.
pub(crate) enum Content<'a> {
    Held(&'a dyn LibraryStore),
    Opened(Box<dyn LibraryStore + 'a>),
}

impl Content<'_> {
    pub(crate) fn store(&self) -> &dyn LibraryStore {
        match self {
            Self::Held(store) => *store,
            Self::Opened(store) => store.as_ref(),
        }
    }
}

/// A state of the library a walk reads templates from: its content, and where the entries read
/// there are read again (`ReadFrom`).
#[derive(Clone, Copy)]
pub(crate) struct Reading<'a> {
    pub content: &'a dyn LibraryStore,
    pub from: &'a ReadFrom,
}

impl<'a> Reading<'a> {
    /// The library as it is now.
    pub(crate) fn now(store: &'a dyn LibraryStore) -> Self {
        Self {
            content: store,
            from: &ReadFrom::Now,
        }
    }
}

/// Where the template a link names is read, open while the walk is inside it.
pub(crate) struct LinkedReading<'a> {
    content: Content<'a>,
    from: ReadFrom,
}

impl LinkedReading<'_> {
    pub(crate) fn reading(&self) -> Reading<'_> {
        Reading {
            content: self.content.store(),
            from: &self.from,
        }
    }
}

/// Where the template `reference` names is read, for a link in a template read from `linker`,
/// opening nothing: a link without a version is read where its linker is, one with a version
/// at its release; `None` when the template has no release of that version. Both walks call
/// this before their cycle and diamond checks, so a missing version is refused wherever the
/// link is met, and the two agree on whether a template is broken (the first problem each
/// names can differ across sibling links).
pub(crate) fn locate_link(
    releases: &dyn ReleaseStore,
    reference: &TemplateReference,
    linker: &ReadFrom,
) -> Result<Option<ReadFrom>, StoreError> {
    if reference.version().is_none() {
        return Ok(Some(linker.clone()));
    }
    let found = find_release(releases, reference)?;
    Ok(found.map(|release| ReadFrom::Release {
        reference: reference.clone(),
        release,
    }))
}

/// Opens `from`, located for a link in a template read at `linker`. A link read where its
/// linker is read (one without a version) shares the linker's content.
pub(crate) fn open_linked<'a>(
    library: Library<'a>,
    from: ReadFrom,
    linker: Reading<'a>,
) -> Result<LinkedReading<'a>, StoreError> {
    let content = if &from == linker.from {
        Content::Held(linker.content)
    } else {
        from.open(library)?
    };
    Ok(LinkedReading { content, from })
}
