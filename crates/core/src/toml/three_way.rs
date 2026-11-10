//! The 3-way merge of an update, key by key (ADR-004): a key changed on one side only takes that
//! side's value; a key changed on both sides to different values is a conflict.

use std::collections::HashSet;

use toml_edit::{DocumentMut, Item, Table};

use super::conflict::{conflicted_by_lines, marked_block, written, Conflicts, Versions};
use super::items::{fingerprint, place};
use super::line_ending::restore;
use crate::merge::MergeOutcome;

/// `None` when one of the three is not valid TOML: the caller then merges lines. A conflict no
/// key line can show is merged by lines here, and stays a conflict (`conflicted_by_lines`).
pub(super) fn merge(base_text: &str, ours: &str, theirs_text: &str) -> Option<MergeOutcome> {
    let base: DocumentMut = base_text.parse().ok()?;
    let mut merged: DocumentMut = ours.parse().ok()?;
    let theirs: DocumentMut = theirs_text.parse().ok()?;
    let mut conflicts = Conflicts::avoiding(&[base_text, ours, theirs_text].concat());
    let mut root = Level {
        base: base.as_table(),
        theirs: theirs.as_table(),
        key_prefix: String::new(),
        conflicts: &mut conflicts,
    };
    root.merge_into(merged.as_table_mut());
    if conflicts.gave_up() {
        return Some(conflicted_by_lines(base_text, ours, theirs_text));
    }
    Some(outcome(&conflicts, merged.to_string(), ours))
}

fn outcome(conflicts: &Conflicts, text: String, ours: &str) -> MergeOutcome {
    if conflicts.is_empty() {
        MergeOutcome::Clean(restore(ours, text))
    } else {
        MergeOutcome::Conflicted(restore(ours, conflicts.mark(&text)))
    }
}

enum Decision {
    Keep,
    TakeTheirs,
    MergeTables,
    Conflict,
}

/// One table of the base and of the new render, and the conflicts found so far. The file's own
/// table (`ours`) is the one that changes. `key_prefix` is what a dotted key (`a.b = 1`) adds in
/// front of the key's own name, so a conflict names the key as the file writes it.
struct Level<'a> {
    base: &'a Table,
    theirs: &'a Table,
    key_prefix: String,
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
                Decision::Conflict => match self.conflict_block(&name, &versions) {
                    Some(block) => self.conflicts.record(ours, &name, block),
                    None => self.conflicts.give_up(),
                },
            }
        }
    }

    /// `None` when a version is not a plain value: no key line can show it.
    fn conflict_block(&self, name: &str, versions: &Versions) -> Option<String> {
        let path = format!("{}{}", self.key_prefix, written(name));
        versions
            .are_plain_values()
            .then(|| marked_block(&path, versions))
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
            let key_prefix = self.child_prefix(ours_child, name);
            let conflicts = &mut *self.conflicts;
            let mut child = Level {
                base,
                theirs,
                key_prefix,
                conflicts,
            };
            child.merge_into(ours_child);
            keep_written(ours_child);
        }
    }
}

/// A dotted or implicit table with no keys left writes nothing, so the table would vanish from the
/// file although both sides still have it: it is written as its own empty `[header]` instead.
fn keep_written(table: &mut Table) {
    if table.is_empty() {
        table.set_dotted(false);
        table.set_implicit(false);
    }
}

impl Level<'_> {
    /// A dotted table's keys sit on the lines of its parent, so its name stays in front of them.
    fn child_prefix(&self, child: &Table, name: &str) -> String {
        if child.is_dotted() {
            format!("{}{}.", self.key_prefix, written(name))
        } else {
            String::new()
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
