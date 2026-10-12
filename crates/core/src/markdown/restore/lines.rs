//! The line merge of a restore: like the update's 3-way merge, but two changes conflict only
//! when they overlap. A change that merely touches another (the line just before the template's
//! part) applies with it, as both say exactly which lines of the base they replace.

use std::iter::Peekable;
use std::ops::Range;
use std::vec::IntoIter;

use diffy::{DiffOptions, HunkRange};

/// The merge of both sides' changes to `base`; `None` when two of them overlap and differ.
pub(super) fn merge_touching(base: &str, ours: &str, theirs: &str) -> Option<String> {
    let mut merged = Merged::of(base);
    let mut ours = changes(base, ours).into_iter().peekable();
    let mut theirs = changes(base, theirs).into_iter().peekable();
    while let Some(change) = next_change(&mut ours, &mut theirs).ok()? {
        merged.apply(&change);
    }
    Some(merged.finish())
}

/// One change of a side: the base lines `old` become `new`. An empty `old` inserts before it.
#[derive(PartialEq, Eq)]
struct Change<'a> {
    old: Range<usize>,
    new: Vec<&'a str>,
}

type Changes<'a> = Peekable<IntoIter<Change<'a>>>;

/// Two changes claim the same place in the base.
struct Overlap;

/// The change of either side that comes first in the base; one both sides made counts once.
fn next_change<'a>(
    ours: &mut Changes<'a>,
    theirs: &mut Changes<'a>,
) -> Result<Option<Change<'a>>, Overlap> {
    Ok(match (ours.peek(), theirs.peek()) {
        (Some(mine), Some(other)) if mine == other => {
            theirs.next();
            ours.next()
        }
        (Some(mine), Some(other)) if mine.overlaps(other) => return Err(Overlap),
        (Some(mine), Some(other)) if other.comes_before(mine) => theirs.next(),
        (Some(_), _) => ours.next(),
        (None, _) => theirs.next(),
    })
}

impl Change<'_> {
    fn inserts(&self) -> bool {
        self.old.is_empty()
    }

    /// A shared line, an insert strictly inside the other's lines, or two inserts at one point
    /// (their order is unknown). An insert at either end of the other's lines only touches them.
    fn overlaps(&self, other: &Self) -> bool {
        match (self.inserts(), other.inserts()) {
            (true, true) => self.old.start == other.old.start,
            (true, false) => strictly_inside(self.old.start, &other.old),
            (false, true) => strictly_inside(other.old.start, &self.old),
            (false, false) => self.old.start < other.old.end && other.old.start < self.old.end,
        }
    }

    /// At one start an insert goes before the lines the other change replaces.
    fn comes_before(&self, other: &Self) -> bool {
        (self.old.start, !self.inserts()) < (other.old.start, !other.inserts())
    }
}

fn strictly_inside(point: usize, range: &Range<usize>) -> bool {
    range.start < point && point < range.end
}

/// The base with the changes applied so far, in base order.
struct Merged<'a> {
    base: Vec<&'a str>,
    text: String,
    /// The first base line not yet copied or replaced.
    cursor: usize,
}

impl<'a> Merged<'a> {
    fn of(base: &'a str) -> Self {
        Self {
            base: base.split_inclusive('\n').collect(),
            text: String::with_capacity(base.len()),
            cursor: 0,
        }
    }

    fn apply(&mut self, change: &Change) {
        self.copy_base_until(change.old.start);
        change.new.iter().for_each(|line| self.text.push_str(line));
        self.cursor = change.old.end;
    }

    fn finish(mut self) -> String {
        self.copy_base_until(self.base.len());
        self.text
    }

    fn copy_base_until(&mut self, end: usize) {
        let lines = &self.base[self.cursor..end];
        lines.iter().for_each(|line| self.text.push_str(line));
        self.cursor = end;
    }
}

/// The changes from `base` to `side` in base order. Without context lines, `diffy` keeps two
/// changes with an unchanged line between them in separate hunks.
fn changes<'a>(base: &str, side: &'a str) -> Vec<Change<'a>> {
    let side_lines: Vec<&str> = side.split_inclusive('\n').collect();
    let patch = DiffOptions::new()
        .set_context_len(0)
        .create_patch(base, side);
    let hunks = patch.hunks().iter();
    hunks
        .map(|hunk| Change {
            old: lines_of(hunk.old_range()),
            new: side_lines[lines_of(hunk.new_range())].to_vec(),
        })
        .collect()
}

/// A hunk's range as line indices. `diffy` counts from one, except that an empty range names the
/// line it comes after.
fn lines_of(range: HunkRange) -> Range<usize> {
    let start = if range.is_empty() {
        range.start()
    } else {
        range.start() - 1
    };
    start..start + range.len()
}
