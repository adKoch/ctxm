//! What the update does with one key or value, from its three versions (ADR-004, ADR-020 §5).

use super::array_entries;
use super::entries::replaced_differently;
use crate::json::syntax::{Kind, Member, Node};

/// One key's value in the base (the last render), the file (`ours`) and the new render
/// (`theirs`). `None` means the key is absent there.
#[derive(Clone, Copy)]
pub(super) struct Versions<'a> {
    pub base: Option<&'a Node>,
    pub ours: Option<&'a Node>,
    pub theirs: Option<&'a Node>,
}

/// One key of an object: its three members, where the file has it, and the file's member
/// before it (a conflict on a last member needs that member's comma).
pub(super) struct Key<'a> {
    pub base: Option<&'a Member>,
    pub ours: Option<(usize, &'a Member)>,
    pub theirs: Option<&'a Member>,
    pub previous: Option<&'a Member>,
}

impl<'a> Key<'a> {
    /// `members` are the base's, the file's and the new render's members of one object.
    pub fn named(name: &str, members: [&'a [Member]; 3]) -> Self {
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

pub(super) enum Decision {
    Keep,
    TakeTheirs,
    MergeObjects,
    MergeArrays,
    Conflict,
}

impl<'a> Versions<'a> {
    pub fn of_members(
        base: Option<&'a Member>,
        ours: Option<&'a Member>,
        theirs: Option<&'a Member>,
    ) -> Self {
        let value = |member: Option<&'a Member>| member.map(|member| &member.value);
        Self {
            base: value(base),
            ours: value(ours),
            theirs: value(theirs),
        }
    }

    /// Objects on both sides merge key by key and arrays entry by entry, unless the base had
    /// another kind of value there, or both replaced one entry differently (a conflict). Otherwise a
    /// value changed on one side only takes that side, and one changed differently on both is a
    /// conflict. Values compare as JSON, not as text.
    pub fn decide(&self) -> Decision {
        if self.both_are(|kind| matches!(kind, Kind::Object(_))) {
            Decision::MergeObjects
        } else if self.both_are(|kind| matches!(kind, Kind::Array(_))) {
            self.merge_or_conflict_entries()
        } else if same(self.theirs, self.base) || same(self.ours, self.theirs) {
            Decision::Keep
        } else if same(self.ours, self.base) {
            Decision::TakeTheirs
        } else {
            Decision::Conflict
        }
    }

    /// Arrays merge entry by entry unless both sides replaced one entry differently.
    fn merge_or_conflict_entries(&self) -> Decision {
        let entries = |node: Option<&'a Node>| array_entries(node.map(|node| &node.kind));
        if replaced_differently(entries(self.base), entries(self.ours), entries(self.theirs)) {
            Decision::Conflict
        } else {
            Decision::MergeArrays
        }
    }

    fn both_are(&self, is_kind: impl Fn(&Kind) -> bool) -> bool {
        let is = |node: Option<&Node>| node.is_some_and(|node| is_kind(&node.kind));
        is(self.ours) && is(self.theirs) && (self.base.is_none() || is(self.base))
    }
}

fn same(left: Option<&Node>, right: Option<&Node>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => left.same_value(right),
        (None, None) => true,
        _ => false,
    }
}
