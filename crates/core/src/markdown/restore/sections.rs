//! The restore section by section. A section only the render has is the template's and goes;
//! one only the original has (a `markdown-replace` took it out) comes back; one only the user has
//! stays. A section all three have merges its lines, and the blank lines after them on their own,
//! so the spacing the template put before its part goes with that part.

use super::super::lines::content_end;
use super::lines::merge_touching;
use super::parts::{parts, Added, Part, Side};
use crate::line_ending::LineEnding;

pub(super) enum Sectioned {
    Clean(String),
    /// A user edit overlaps the template's part, or both sides added sections at one place.
    Conflict,
    /// The sections cannot be lined up (a side moved one, or the user's side lost a section the
    /// template wrote or changed): the restore merges the whole text.
    Unaligned,
}

/// Base the render, ours the file on disk, theirs the original; none with a byte-order mark.
pub(super) fn restore(base: &str, ours: &str, theirs: &str) -> Sectioned {
    let base_parts = parts(base, "");
    let our_side = Side::of(parts(ours, base), &base_parts);
    let their_side = Side::of(parts(theirs, base), &base_parts);
    let (Some(ours_placed), Some(theirs_placed)) = (our_side, their_side) else {
        return Sectioned::Unaligned;
    };
    let ending = LineEnding::of_file_or_fragment(ours.as_bytes(), theirs.as_bytes());
    let mut restored = Restored::new(ending);
    for (at, base_part) in base_parts.iter().enumerate() {
        let section = match section(base_part, ours_placed.at(at), theirs_placed.at(at)) {
            Ok(section) => section,
            Err(outcome) => return outcome,
        };
        let added = added_after(ours_placed.added_after(at), theirs_placed.added_after(at));
        let Some(added) = added else {
            return Sectioned::Conflict;
        };
        restored.push(&section);
        restored.push_added(&added);
    }
    Sectioned::Clean(restored.text)
}

/// The sections one side added at a place; `None` when both did, differently, as their order
/// is unknown.
fn added_after<'a>(mine: Added<'a>, original: Added<'a>) -> Option<Added<'a>> {
    match (mine.texts.is_empty(), original.texts.is_empty()) {
        (true, _) => Some(original),
        (false, true) => Some(mine),
        (false, false) => (mine.texts == original.texts).then_some(mine),
    }
}

/// One base section, or why the restore cannot give it section by section.
fn section(base: &Part, ours: Option<&Part>, theirs: Option<&Part>) -> Result<String, Sectioned> {
    match (ours, theirs) {
        (Some(ours), Some(theirs)) => merge_part(base, ours, theirs).ok_or(Sectioned::Conflict),
        // The template's section goes, unless the user edited its text.
        (Some(ours), None) if ours.body == base.body => Ok(String::new()),
        (Some(_), None) => Err(Sectioned::Conflict),
        // The user's side lost a section: a heading edit (renamed, re-levelled, deleted, or a
        // parent renamed) moved its text to where no section lines up with it, or the user
        // deleted it. Only the whole-text merge sees what of the template's part is there.
        (None, _) => Err(Sectioned::Unaligned),
    }
}

fn merge_part(base: &Part, ours: &Part, theirs: &Part) -> Option<String> {
    let body = merge_touching(&base.body, &ours.body, &theirs.body)?;
    let tail = three_way(base.tail, ours.tail, theirs.tail);
    let added_break = three_way(base.added_break, ours.added_break, theirs.added_break);
    let mut text = format!("{body}{tail}");
    if let (true, Some(added)) = (tail.is_empty(), added_break) {
        if text.ends_with(added) {
            text.truncate(text.len() - added.len());
        }
    }
    Some(text)
}

/// The side that changed it wins; when both did, the user's.
fn three_way<T: PartialEq>(base: T, ours: T, theirs: T) -> T {
    if ours == base {
        theirs
    } else {
        ours
    }
}

/// The restored text so far.
struct Restored {
    ending: LineEnding,
    text: String,
}

impl Restored {
    fn new(ending: LineEnding) -> Self {
        Self {
            ending,
            text: String::new(),
        }
    }

    /// A section that ended the file without a line break gets one when text follows it.
    fn push(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text
                .push_str(self.ending.break_after(self.text.as_bytes()));
        }
        self.text.push_str(text);
    }

    /// Added sections keep the blank lines their side put before them, also where a section that
    /// went (the template's) stood between them and what is before them now.
    fn push_added(&mut self, added: &Added) {
        if added.texts.is_empty() {
            return;
        }
        self.text
            .truncate(content_end(&self.text, 0, self.text.len()));
        self.push(added.spacing);
        added.texts.iter().for_each(|text| self.push(text));
    }
}
