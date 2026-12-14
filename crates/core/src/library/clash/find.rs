//! Which layers clash, from what a flattening used and what each layer wrote: pure.

use crate::library::flattened::FlatEntry;
use crate::library::layer::{Layer, LayerKey};

/// An entry the flattening uses, the layer it came from, and another layer of the same template
/// that wrote it too.
pub(super) struct Pair<'w> {
    pub entry: &'w FlatEntry,
    pub used: &'w Layer,
    pub replaced: &'w Layer,
}

/// For each entry used, in order, every other pin of the template it came from that wrote it.
/// An entry a linking template overrode is that template's, so only its own layers can clash.
pub(super) fn clashing<'w>(entries: &'w [FlatEntry], layers: &'w [Layer]) -> Vec<Pair<'w>> {
    entries
        .iter()
        .flat_map(|entry| pairs_for(entry, layers))
        .collect()
}

fn pairs_for<'w>(entry: &'w FlatEntry, layers: &'w [Layer]) -> Vec<Pair<'w>> {
    let used_key = LayerKey::of(&entry.source, &entry.read_from);
    let writers: Vec<&Layer> = layers.iter().filter(|layer| writes(layer, entry)).collect();
    let Some(used) = writers.iter().find(|layer| layer.key() == used_key) else {
        return Vec::new();
    };
    let others = writers.iter().filter(|layer| layer.key() != used_key);
    others
        .map(|replaced| Pair {
            entry,
            used,
            replaced,
        })
        .collect()
}

fn writes(layer: &Layer, entry: &FlatEntry) -> bool {
    let key = (entry.fragment.clone(), entry.target.clone());
    layer.template == entry.source && layer.writes.contains(&key)
}
