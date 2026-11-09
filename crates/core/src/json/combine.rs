//! Combining a fragment into an existing JSON file (ADR-020 §2–4): objects by key all the way
//! down, arrays by union. The result is a list of edits to the file's text, so everything the
//! fragment does not touch stays byte for byte.

use super::edits::Edits;
use super::layout::{Document, Layout, NewEntry};
use super::syntax::{Kind, Member, Node};

/// What happens when both sides have a key with different values that are not both objects or
/// both arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Clash {
    KeepExisting,
    UseFragment,
}

/// The existing text with the fragment merged in.
pub(super) fn merge(existing: &Document, fragment: &Document, clash: Clash) -> String {
    let mut plan = Plan {
        edits: Edits::new(existing.text, Layout::of(existing, fragment)),
        clash,
    };
    plan.merge_value(&existing.root, &fragment.root);
    // A combine edits each range once (a replaced value is never entered), so nothing overlaps.
    plan.edits
        .applied()
        .unwrap_or_else(|| existing.text.to_string())
}

struct Plan<'a> {
    edits: Edits<'a>,
    clash: Clash,
}

impl Plan<'_> {
    fn merge_value(&mut self, existing: &Node, fragment: &Node) {
        match (&existing.kind, &fragment.kind) {
            (Kind::Object(members), Kind::Object(from)) => {
                self.merge_members(existing, members, from)
            }
            (Kind::Array(entries), Kind::Array(from)) => self.add_missing(existing, entries, from),
            _ if self.clash == Clash::UseFragment && !existing.same_value(fragment) => {
                self.edits.replace(existing, fragment)
            }
            _ => {}
        }
    }

    fn merge_members(&mut self, object: &Node, members: &[Member], from: &[Member]) {
        let mut added = Vec::new();
        for member in from {
            match Member::find(members, &member.key) {
                Some(found) => self.merge_value(&found.value, &member.value),
                None => added.push(NewEntry::Member(member)),
            }
        }
        self.edits.extend(object, &added);
    }

    /// The fragment's entries the array lacks, in the fragment's order, each once.
    fn add_missing(&mut self, array: &Node, entries: &[Node], from: &[Node]) {
        let mut added: Vec<&Node> = Vec::new();
        for node in from {
            let mut present = entries.iter().chain(added.iter().copied());
            if !present.any(|entry| entry.same_value(node)) {
                added.push(node);
            }
        }
        let added: Vec<NewEntry> = added.into_iter().map(NewEntry::Element).collect();
        self.edits.extend(array, &added);
    }
}
