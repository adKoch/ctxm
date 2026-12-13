//! Which of the project's templates write each target (lock format 5, ADR-022 §3). The whole's
//! entries name the template whose settings won, which can be a linked one, so each project
//! template is flattened and its fragments read on its own: a file belongs to every project
//! template whose fragments target it. Reading the fragments, not only the entries, expands a
//! directory fragment into its files, as the apply does.

use std::collections::BTreeMap;

use crate::apply::{fragments, ApplyError};
use crate::history::ManagedFile;
use crate::rendering::RenderContext;
use std::slice;

use crate::library::{flatten_listed, Library, Listed};

/// The project templates that target each path, in the project's order.
pub(super) struct Writers(BTreeMap<String, Vec<String>>);

impl Writers {
    pub fn read(
        library: Library<'_>,
        templates: &[Listed],
        context: &RenderContext,
    ) -> Result<Self, ApplyError> {
        let mut writers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for template in templates {
            for target in targets_of(library, template, context)? {
                let names = writers.entry(target).or_default();
                if names.last() != Some(&template.name) {
                    names.push(template.name.clone());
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

/// Every target file of `template`'s fragments, a directory fragment's files included.
fn targets_of(
    library: Library<'_>,
    template: &Listed,
    context: &RenderContext,
) -> Result<Vec<String>, ApplyError> {
    let entries = flatten_listed(library, slice::from_ref(template))?.entries;
    let entries = fragments::render_targets(&entries, context)?;
    let files = fragments::read(library, &entries)?;
    Ok(files.into_iter().map(|file| file.entry.target).collect())
}
