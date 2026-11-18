//! Which of the project's templates write each target (lock format 5, ADR-022 §3). The whole's
//! entries name the template whose settings won, which can be a linked one, so each project
//! template is flattened on its own: a file belongs to every project template that targets it.

use std::collections::BTreeMap;

use crate::history::ManagedFile;
use crate::library::{flatten, LibraryError, LibraryStore};

/// The project templates that target each path, in the project's order.
pub(super) struct Writers(BTreeMap<String, Vec<String>>);

impl Writers {
    pub fn read(library: &dyn LibraryStore, templates: &[String]) -> Result<Self, LibraryError> {
        let mut writers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for template in templates {
            for entry in flatten(library, template)?.entries {
                let names = writers.entry(entry.target).or_default();
                if names.last() != Some(template) {
                    names.push(template.clone());
                }
            }
        }
        Ok(Self(writers))
    }

    /// The templates `path` belongs to after the update: those it belonged to that still write
    /// it, in the order they were applied, then the ones that write it now, in the project's
    /// order.
    pub fn templates_of(&self, path: &str, managed: Option<&ManagedFile>) -> Vec<String> {
        let writing = self.0.get(path).map_or(&[][..], Vec::as_slice);
        let before = managed.map_or(&[][..], |file| file.templates.as_slice());
        let kept = before.iter().filter(|name| writing.contains(name));
        let joined = writing.iter().filter(|name| !before.contains(name));
        kept.chain(joined).cloned().collect()
    }
}
