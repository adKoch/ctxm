//! The 3-way merge of an update, per key and per array entry (ADR-004, ADR-020 §5): a key or entry
//! changed on one side only takes that side; a key changed differently on both is a conflict. The
//! file (`ours`) is edited in place, so its order and layout stay.

mod conflict;
mod decision;
mod removal;

use super::edits::Edits;
use super::layout::{Document, Layout, NewEntry};
use super::syntax::{Kind, Member, Node};
use crate::merge::{line_ending_of, MergeOutcome};
use conflict::{ConflictingMember, Sides};
use decision::{Decision, Versions};
use removal::removals;

/// `None` when the result cannot be written per key: the roots differ in kind, or a conflict
/// has no lines of its own in the file. The caller then merges lines.
pub(super) fn merge(base: &Document, ours: &Document, theirs: &Document) -> Option<MergeOutcome> {
    let mut update = Update {
        edits: Edits::new(ours.text, Layout::of(ours, theirs)),
        sides: Sides {
            base: base.text,
            theirs: theirs.text,
            line_ending: line_ending_of(ours.text),
        },
        conflicts: 0,
        unmarkable: false,
    };
    update.merge_inside(Some(&base.root), &ours.root, &theirs.root);
    update.outcome()
}

struct Update<'a> {
    edits: Edits<'a>,
    sides: Sides<'a>,
    conflicts: usize,
    unmarkable: bool,
}

/// One key of an object: its three versions, where the file has it, and the file's member
/// before it (a conflict on a last member needs that member's comma).
struct Key<'a> {
    base: Option<&'a Member>,
    ours: Option<(usize, &'a Member)>,
    theirs: Option<&'a Member>,
    previous: Option<&'a Member>,
}

impl<'a> Key<'a> {
    /// `members` are the base's, the file's and the new render's members of one object.
    fn named(name: &str, members: [&'a [Member]; 3]) -> Self {
        let [base, ours, theirs] = members;
        let found = ours
            .iter()
            .enumerate()
            .find(|(_, member)| member.key == name);
        let before = found.and_then(|(index, _)| index.checked_sub(1));
        Self {
            base: Member::find(base, name),
            ours: found,
            theirs: Member::find(theirs, name),
            previous: before.map(|index| &ours[index]),
        }
    }
}

impl<'a> Update<'a> {
    fn outcome(self) -> Option<MergeOutcome> {
        let conflicted = self.conflicts > 0;
        let text = self.edits.applied().filter(|_| !self.unmarkable)?;
        Some(match conflicted {
            true => MergeOutcome::Conflicted(text),
            false => MergeOutcome::Clean(text),
        })
    }

    /// Two objects merge by key, two arrays by entry; anything else cannot be merged inside.
    fn merge_inside(&mut self, base: Option<&'a Node>, ours: &'a Node, theirs: &'a Node) {
        let versions = Versions {
            base,
            ours: Some(ours),
            theirs: Some(theirs),
        };
        let base_kind = base.map(|base| &base.kind);
        match (versions.decide(), &ours.kind, &theirs.kind) {
            (Decision::MergeObjects, Kind::Object(members), Kind::Object(from)) => {
                self.merge_members(ours, [base_members(base_kind), members, from])
            }
            (Decision::MergeArrays, Kind::Array(entries), Kind::Array(from)) => {
                self.merge_entries(ours, [base_entries(base_kind), entries, from])
            }
            (Decision::Keep, _, _) => {}
            _ => self.unmarkable = true,
        }
    }

    /// `members` are the base's, the file's and the new render's members of `object`.
    fn merge_members(&mut self, object: &'a Node, members: [&'a [Member]; 3]) {
        let [base, _, theirs] = members;
        let mut changes = Changes::default();
        for name in key_names(base, theirs) {
            self.merge_key(Key::named(name, members), &mut changes);
        }
        self.change(object, changes);
    }

    // One arm per decision and side reads better than a split match, so this runs past 20 lines.
    fn merge_key(&mut self, key: Key<'a>, changes: &mut Changes<'a>) {
        let ours = key.ours.map(|(_, member)| member);
        let versions = Versions::of_members(key.base, ours, key.theirs);
        match (versions.decide(), key.ours, key.theirs) {
            (Decision::MergeObjects | Decision::MergeArrays, Some((_, mine)), Some(new)) => {
                self.merge_inside(versions.base, &mine.value, &new.value)
            }
            (Decision::TakeTheirs, Some((_, mine)), Some(new)) => {
                self.edits.replace(&mine.value, &new.value)
            }
            (Decision::TakeTheirs, None, Some(new)) => changes.added.push(NewEntry::Member(new)),
            (Decision::TakeTheirs, Some((index, _)), None) => changes.removed.push(index),
            (Decision::Conflict, Some((_, mine)), theirs) => self.conflict(ConflictingMember {
                base: key.base,
                ours: mine,
                theirs,
                previous: key.previous,
            }),
            (Decision::Conflict, None, _) => self.unmarkable = true,
            _ => {}
        }
    }

    /// An entry the new render dropped goes, one it added comes, each once; the file's own
    /// entries stay. Array entries have no identity but their value, so they never conflict.
    fn merge_entries(&mut self, array: &'a Node, entries: [&'a [Node]; 3]) {
        let [base, ours, theirs] = entries;
        let removed = (0..ours.len())
            .filter(|&index| contains(base, &ours[index]) && !contains(theirs, &ours[index]))
            .collect();
        let mut added: Vec<&Node> = Vec::new();
        for entry in theirs {
            let known = contains(base, entry) || contains(ours, entry);
            if !known && !added.iter().any(|new| new.same_value(entry)) {
                added.push(entry);
            }
        }
        let added = added.into_iter().map(NewEntry::Element).collect();
        self.change(array, Changes { removed, added });
    }

    fn conflict(&mut self, member: ConflictingMember) {
        match self.sides.marked(self.edits.text, &member) {
            Some(edit) => {
                self.edits.push(edit);
                self.conflicts += 1;
            }
            None => self.unmarkable = true,
        }
    }

    /// A container that loses every entry is written anew with the added ones. Removals go in
    /// the file's order, which a file that reordered its keys does not share with the render.
    fn change(&mut self, container: &Node, mut changes: Changes<'a>) {
        let emptied = changes.removed.len() == container.entry_spans().len();
        if !changes.removed.is_empty() && emptied {
            let edit = self.edits.filled(container, &changes.added);
            self.edits.push(edit);
            return;
        }
        changes.removed.sort_unstable();
        for removal in removals(self.edits.text, container, &changes.removed) {
            self.edits.push(removal);
        }
        self.edits.extend(container, &changes.added);
    }
}

/// What the new render takes out of one container and adds to it.
#[derive(Default)]
struct Changes<'a> {
    removed: Vec<usize>,
    added: Vec<NewEntry<'a>>,
}

fn base_members(base: Option<&Kind>) -> &[Member] {
    match base {
        Some(Kind::Object(members)) => members,
        _ => &[],
    }
}

fn base_entries(base: Option<&Kind>) -> &[Node] {
    match base {
        Some(Kind::Array(entries)) => entries,
        _ => &[],
    }
}

/// Keys of the new render first, in its order, then keys only the base had.
fn key_names<'a>(base: &'a [Member], theirs: &'a [Member]) -> Vec<&'a str> {
    let mut names: Vec<&str> = theirs.iter().map(|member| member.key.as_str()).collect();
    for member in base {
        if !names.contains(&member.key.as_str()) {
            names.push(&member.key);
        }
    }
    names
}

fn contains(entries: &[Node], entry: &Node) -> bool {
    entries.iter().any(|present| present.same_value(entry))
}
