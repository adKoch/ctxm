//! The 3-way merge of an update, key by key (ADR-004): a key changed on one side only takes that
//! side's value; a key changed on both sides to different values is a conflict.

use std::collections::HashSet;

use toml_edit::{DocumentMut, Item, Table};

use super::conflict::{marked_block, Conflicts, Versions};
use super::items::{fingerprint, place};
use crate::merge::MergeOutcome;

/// `None` when one of the three is not valid TOML: the caller then merges lines.
pub(super) fn merge(base: &str, ours: &str, theirs: &str) -> Option<MergeOutcome> {
    let base: DocumentMut = base.parse().ok()?;
    let mut merged: DocumentMut = ours.parse().ok()?;
    let theirs: DocumentMut = theirs.parse().ok()?;
    let mut conflicts = Conflicts::default();
    let mut root = Level {
        base: base.as_table(),
        theirs: theirs.as_table(),
        conflicts: &mut conflicts,
    };
    root.merge_into(merged.as_table_mut());
    let text = merged.to_string();
    Some(if conflicts.is_empty() {
        MergeOutcome::Clean(text)
    } else {
        MergeOutcome::Conflicted(conflicts.mark(&text))
    })
}

enum Decision {
    Keep,
    TakeTheirs,
    MergeTables,
    Conflict,
}

/// One table of the base and of the new render, and the conflicts found so far. The file's own
/// table (`ours`) is the one that changes.
struct Level<'a> {
    base: &'a Table,
    theirs: &'a Table,
    conflicts: &'a mut Conflicts,
}

impl Level<'_> {
    fn merge_into(&mut self, ours: &mut Table) {
        for name in key_names(self.base, self.theirs) {
            let versions = Versions {
                base: self.base.get(&name),
                ours: ours.get(&name),
                theirs: self.theirs.get(&name),
            };
            match decide(&versions) {
                Decision::Keep => {}
                Decision::TakeTheirs => take_theirs(ours, self.theirs, &name),
                Decision::MergeTables => self.merge_child(ours, &name),
                Decision::Conflict => {
                    let block = marked_block(&name, &versions);
                    self.conflicts.record(ours, &name, block);
                }
            }
        }
    }

    fn merge_child(&mut self, ours: &mut Table, name: &str) {
        let empty = Table::new();
        let base = self
            .base
            .get(name)
            .and_then(Item::as_table)
            .unwrap_or(&empty);
        let theirs = self.theirs.get(name).and_then(Item::as_table);
        let ours_child = ours.get_mut(name).and_then(Item::as_table_mut);
        if let (Some(ours_child), Some(theirs)) = (ours_child, theirs) {
            let conflicts = &mut *self.conflicts;
            let mut child = Level {
                base,
                theirs,
                conflicts,
            };
            child.merge_into(ours_child);
        }
    }
}

/// Keys of the new render first, in its order, then keys only the base had.
fn key_names(base: &Table, theirs: &Table) -> Vec<String> {
    let mut seen = HashSet::new();
    let names = theirs.iter().chain(base.iter()).map(|(name, _)| name);
    names
        .filter(|name| seen.insert(*name))
        .map(str::to_string)
        .collect()
}

fn decide(versions: &Versions) -> Decision {
    if both_tables(versions) {
        return Decision::MergeTables;
    }
    let same = |left, right| same_item(left, right);
    if same(versions.theirs, versions.base) || same(versions.ours, versions.theirs) {
        Decision::Keep
    } else if same(versions.ours, versions.base) {
        Decision::TakeTheirs
    } else {
        Decision::Conflict
    }
}

/// Tables on both sides merge key by key unless the base had something else under that name.
fn both_tables(versions: &Versions) -> bool {
    let tables = (versions.ours, versions.theirs);
    matches!(tables, (Some(Item::Table(_)), Some(Item::Table(_))))
        && versions.base.is_none_or(Item::is_table)
}

fn same_item(left: Option<&Item>, right: Option<&Item>) -> bool {
    left.map(fingerprint) == right.map(fingerprint)
}

fn take_theirs(ours: &mut Table, theirs: &Table, name: &str) {
    match theirs.get_key_value(name) {
        Some((key, item)) => place(ours, key, item),
        None => {
            ours.remove(name);
        }
    }
}
