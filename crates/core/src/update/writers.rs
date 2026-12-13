//! Which of the project's template instances write each target (lock format 5 & 9, ADR-022 §3,
//! REQ-014 §12). Built directly from the per-instance rendered fragments before shared-target
//! deduplication, so every emitting instance is recorded in `ManagedFile.templates` even when an
//! identical write is deduplicated.

use std::collections::BTreeMap;

use crate::apply::fragments::RenderedFragment;
use crate::history::ManagedFile;

/// The canonical labels of project template instances that target each path, in project order.
pub(super) struct Writers(BTreeMap<String, Vec<String>>);

impl Writers {
    /// Collects every non-own emitting instance label per target path, preserving project order
    /// and listing each instance at most once per path.
    pub fn from_fragments(fragments: &[RenderedFragment]) -> Self {
        let mut writers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for part in fragments {
            if part.fragment.entry.is_own() {
                continue;
            }
            let names = writers
                .entry(part.fragment.entry.target.clone())
                .or_default();
            if !names.contains(&part.owner) {
                names.push(part.owner.clone());
            }
        }
        Self(writers)
    }

    /// The instance labels `path` belongs to after the update: those it belonged to that still
    /// write it, in the order they were applied, then the ones that write it now, in project order.
    pub fn templates_of(&self, path: &str, managed: Option<&ManagedFile>) -> Vec<String> {
        let writing = self.0.get(path).map_or(&[][..], Vec::as_slice);
        let before = managed.map_or(&[][..], |file| file.templates.as_slice());
        let kept = before.iter().filter(|name| writing.contains(name));
        let joined = writing.iter().filter(|name| !before.contains(name));
        kept.chain(joined).cloned().collect()
    }
}
