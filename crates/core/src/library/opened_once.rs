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

    /// Opens the content `from` names on the first ask, keeps it, and gives the kept one to every
    /// later ask.
    pub(crate) fn open(&mut self, from: &ReadFrom) -> Result<&dyn LibraryStore, StoreError> {
        let position = match self.opened.iter().position(|(held, _)| held == from) {
            Some(position) => position,
            None => self.open_first(from)?,
        };
        let (_, content) = self
            .opened
            .get(position)
            .expect("the position was found in `opened` or pushed to it");
        Ok(content.store())
    }

    fn open_first(&mut self, from: &ReadFrom) -> Result<usize, StoreError> {
        let content = from.open(self.library)?;
        self.opened.push((from.clone(), content));
        Ok(self.opened.len() - 1)
    }
}
