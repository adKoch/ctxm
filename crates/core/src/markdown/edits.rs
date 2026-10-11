//! Planned edits against an untouched text: inserts and one kind of replace, applied in one pass
//! so everything no edit covers stays byte-identical.

use super::lines::{first_line, is_list_item, last_line};
use crate::line_ending::LineEnding;
use std::ops::Range;

/// Edits at one offset apply in this order: what belongs to a matched section comes before the
/// text placed at the end of the document, and added sections come last.
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub(super) enum Rank {
    Matched,
    Preamble,
    Added,
}

/// How a block is set apart from the text that precedes it once placed.
#[derive(Clone, Copy)]
enum Gap {
    Blank,
    Direct,
}

/// Where in the apply order an edit goes and how it is set apart.
#[derive(Clone, Copy)]
struct Placement {
    rank: Rank,
    gap: Gap,
}

struct Edit {
    range: Range<usize>,
    placement: Placement,
    block: String,
}

impl Edit {
    fn new(range: Range<usize>, placement: Placement, block: &str) -> Self {
        Self {
            range,
            placement,
            block: block.to_string(),
        }
    }
}

pub(super) struct EditPlan<'a> {
    text: &'a str,
    ending: LineEnding,
    edits: Vec<Edit>,
}

impl<'a> EditPlan<'a> {
    pub fn new(text: &'a str, ending: LineEnding) -> Self {
        Self {
            text,
            ending,
            edits: Vec::new(),
        }
    }

    /// Inserts the block at `at`, a blank line after what precedes it.
    pub fn insert_set_apart(&mut self, at: usize, rank: Rank, block: &str) {
        let placement = Placement {
            rank,
            gap: Gap::Blank,
        };
        self.edits.push(Edit::new(at..at, placement, block));
    }

    /// Like `insert_set_apart`, but a list item joins the list it follows in the untouched text.
    pub fn insert_joining_lists(&mut self, at: usize, rank: Rank, block: &str) {
        let both_list_items =
            is_list_item(last_line(&self.text[..at])) && is_list_item(first_line(block));
        let gap = if both_list_items {
            Gap::Direct
        } else {
            Gap::Blank
        };
        let placement = Placement { rank, gap };
        self.edits.push(Edit::new(at..at, placement, block));
    }

    /// Replaces `text[start..end]` with the block, which follows the text before `start` directly.
    pub fn replace(&mut self, start: usize, end: usize, block: &str) {
        let placement = Placement {
            rank: Rank::Matched,
            gap: Gap::Direct,
        };
        self.edits.push(Edit::new(start..end, placement, block));
    }

    /// Edits that start inside a replaced range are dropped: the replacement is all it holds.
    /// Each block is composed against the output so far, so edits at one offset see each other.
    pub fn apply(mut self) -> String {
        self.edits
            .sort_by_key(|edit| (edit.range.start, edit.placement.rank));
        let mut applied = String::with_capacity(self.text.len());
        let mut cursor = 0;
        for edit in &self.edits {
            if edit.range.start < cursor {
                continue;
            }
            applied.push_str(&self.text[cursor..edit.range.start]);
            let composed = self.compose(&applied, edit);
            applied.push_str(&composed);
            cursor = edit.range.end;
        }
        applied.push_str(&self.text[cursor..]);
        applied
    }

    /// The text to put after `preceding`: the block on lines of its own, set apart as the edit's
    /// gap says, with the file's line ending.
    fn compose(&self, preceding: &str, edit: &Edit) -> String {
        let block = edit.block.as_str();
        if block.is_empty() {
            return String::new();
        }
        let mut composed = String::new();
        if !preceding.is_empty() && !preceding.ends_with('\n') {
            composed.push_str(self.ending.break_after(preceding.as_bytes()));
        }
        if !preceding.is_empty() && matches!(edit.placement.gap, Gap::Blank) {
            composed.push_str(self.ending.as_str());
        }
        composed.push_str(block);
        if !block.ends_with('\n') {
            composed.push_str(self.ending.break_after(block.as_bytes()));
        }
        composed
    }
}
