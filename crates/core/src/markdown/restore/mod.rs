//! The restore of an unapply (ADR-016 decision 1): the template's part comes out of a Markdown
//! file and the user's edits stay, also next to it. Base is the stored render, ours the file on
//! disk, theirs the stored original. The update's merge (`super::update`) is not this one: there
//! an edit next to a change still conflicts, as both sides may mean the same lines.

mod lines;
mod parts;
mod sections;

use crate::byte_order_mark::split_str;
use crate::merge::{merge_lines, MergeOutcome};
use lines::merge_touching;
use sections::Sectioned;

pub(super) fn restore(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    let (base_mark, base) = split_str(base);
    let (our_mark, ours) = split_str(ours);
    let (their_mark, theirs) = split_str(theirs);
    // The mark is part of the file like a line: the user's change to it wins.
    let mark = if our_mark == base_mark {
        their_mark
    } else {
        our_mark
    };
    let merged = match sections::restore(base, ours, theirs) {
        Sectioned::Clean(text) => Some(text),
        Sectioned::Conflict => None,
        Sectioned::Unaligned => merge_touching(base, ours, theirs),
    };
    match merged {
        Some(text) => MergeOutcome::Clean(format!("{mark}{text}")),
        None => MergeOutcome::Conflicted(format!("{mark}{}", marked(base, ours, theirs))),
    }
}

/// The text of a conflict, marked as the update would mark it. The unapply never writes it: a
/// conflicted file stays as it is.
fn marked(base: &str, ours: &str, theirs: &str) -> String {
    match merge_lines(base, ours, theirs) {
        MergeOutcome::Clean(text) | MergeOutcome::Conflicted(text) => text,
    }
}
