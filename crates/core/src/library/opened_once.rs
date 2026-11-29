//! The states of the library one read needs, each opened once: many entries read from one
//! release, and opening a release's commit costs a tree walk.

use super::handle::Library;
use super::reading::{Content, ReadFrom};
use super::store::{LibraryStore, StoreError};

/// What `read_from` states a reader opened so far, in the order it asked.
pub(crate) struct OpenedOnce<'a> {
    library: Library<'a>,
    opened: Vec<(ReadFrom, Content<'a>)>,
}

impl<'a> OpenedOnce<'a> {
    pub(crate) fn of(library: Library<'a>) -> Self {
        Self {
            library,
            opened: Vec::new(),
        }
    }

    /// The content `from` names, opened by the first ask and kept for the next.
    pub(crate) fn store(&mut self, from: &ReadFrom) -> Result<&dyn LibraryStore, StoreError> {
        let position = match self.opened.iter().position(|(held, _)| held == from) {
            Some(position) => position,
            None => self.open(from)?,
        };
        Ok(self.opened[position].1.store())
    }

    fn open(&mut self, from: &ReadFrom) -> Result<usize, StoreError> {
        let content = from.open(self.library)?;
        self.opened.push((from.clone(), content));
        Ok(self.opened.len() - 1)
    }
}
