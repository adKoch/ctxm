//! The merge that gives an original back: the update's (`update::merge::merge_file`), except
//! that a Markdown file whose two sides both changed takes the template's sections out section by
//! section, keeping a user edit next to them (ADR-016 decision 1). A JSON file needs no exception:
//! the update's merge is already per key and array entry, so it takes the template's keys and
//! entries out and keeps the user's (ADR-020 §6).

use crate::apply::format::handler_for;
use crate::handler::FormatHandler;
use crate::merge::MergeOutcome;
use crate::update::merge::{merge_file, Merged, Sides};
use crate::MarkdownHandler;

/// Base the stored render, ours the file on disk, theirs the stored original.
pub(super) fn restore(sides: &Sides) -> Merged {
    markdown_restore(sides).unwrap_or_else(|| merge_file(sides))
}

/// `None` when `merge_file` decides alone: a side unchanged, a file deleted, not Markdown, or
/// not UTF-8 on every side.
fn markdown_restore(sides: &Sides) -> Option<Merged> {
    let ours = sides.ours?;
    let one_side_unchanged =
        ours == sides.base || ours == sides.theirs || sides.theirs == sides.base;
    let handler = handler_for(sides.path, ours, sides.theirs);
    if one_side_unchanged || handler.name() != MarkdownHandler.name() {
        return None;
    }
    let base = std::str::from_utf8(sides.base).ok()?;
    let theirs = std::str::from_utf8(sides.theirs).ok()?;
    let ours = std::str::from_utf8(ours).ok()?;
    let (text, conflicted) = match MarkdownHandler.restore(base, ours, theirs) {
        MergeOutcome::Clean(text) => (text, false),
        MergeOutcome::Conflicted(text) => (text, true),
    };
    Some(Merged {
        content: Some(text.into_bytes()),
        conflicted,
    })
}
