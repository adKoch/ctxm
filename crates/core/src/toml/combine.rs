//! Combining a fragment into an existing TOML file, table by table and key by key.

use toml_edit::{Item, Table};

use super::items::place;

/// What happens when the fragment has a key the file already has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clash {
    KeepExisting,
    UseFragment,
}

/// Adds the fragment's missing keys to `existing`. Tables found on both sides are merged into;
/// anything else, an array of tables included, is taken or left as a whole.
pub(super) fn add_missing(existing: &mut Table, fragment: &Table, clash: Clash) {
    for (name, item) in fragment.iter() {
        let Some((key, _)) = fragment.get_key_value(name) else {
            continue;
        };
        if !existing.contains_key(name) {
            place(existing, key, item);
            continue;
        }
        match (existing.get_mut(name), item) {
            (Some(Item::Table(inner)), Item::Table(from)) => add_missing(inner, from, clash),
            _ if clash == Clash::UseFragment => place(existing, key, item),
            _ => {}
        }
    }
}
