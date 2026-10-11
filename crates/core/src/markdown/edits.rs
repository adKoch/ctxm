//! Planned edits against an untouched text: inserts and one kind of replace, applied in one pass
//! so everything no edit covers stays byte-identical.

use super::lines::{first_line, is_list_item, last_line};
use crate::line_ending::LineEnding;

/// Edits at one offset apply in this order: what belongs to a matched section comes before the
/// text placed at the end of the document, and added sections come last.
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub(super) enum Rank {
    Matched,
    Preamble,
    Added,
}

struct Edit {
    rank: Rank,
    start: usize,
    end: usize,
    text: String,
}

#[derive(PartialEq)]
enum Gap {
    Blank,
    Direct,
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
        self.push_insert(at, rank, self.compose(at, block, &Gap::Blank));
    }

    /// Like `insert_set_apart`, but a list item joins the list it follows.
    pub fn insert_joining_lists(&mut self, at: usize, rank: Rank, block: &str) {
        let both_list_items =
            is_list_item(last_line(&self.text[..at])) && is_list_item(first_line(block));
        let gap = if both_list_items {
            Gap::Direct
        } else {
            Gap::Blank
        };
        self.push_insert(at, rank, self.compose(at, block, &gap));
    }

    /// Replaces `text[start..end]` with the block, which follows the text before `start` directly.
    pub fn replace(&mut self, start: usize, end: usize, block: &str) {
        let text = self.compose(start, block, &Gap::Direct);
        self.edits.push(Edit {
            rank: Rank::Matched,
            start,
            end,
            text,
        });
    }

    /// Edits that start inside a replaced range are dropped: the replacement is all it holds.
    pub fn apply(mut self) -> String {
        self.edits.sort_by_key(|edit| (edit.start, edit.rank));
        let mut applied = String::with_capacity(self.text.len());
        let mut cursor = 0;
        for edit in &self.edits {
            if edit.start < cursor {
                continue;
            }
            applied.push_str(&self.text[cursor..edit.start]);
            applied.push_str(&edit.text);
            cursor = edit.end;
        }
        applied.push_str(&self.text[cursor..]);
        applied
    }

    fn push_insert(&mut self, at: usize, rank: Rank, text: String) {
        self.edits.push(Edit {
            rank,
            start: at,
            end: at,
            text,
        });
    }

    /// The text to put at `at`: the block on lines of its own, set apart as `gap` says, with the
    /// file's line ending.
    fn compose(&self, at: usize, block: &str, gap: &Gap) -> String {
        if block.is_empty() {
            return String::new();
        }
        let prefix = &self.text[..at];
        let line_break = self.ending.as_str();
        let mut composed = String::new();
        if !prefix.is_empty() && !prefix.ends_with('\n') {
            composed.push_str(self.ending.break_after(prefix.as_bytes()));
        }
        if *gap == Gap::Blank && !prefix.is_empty() {
            composed.push_str(line_break);
        }
        composed.push_str(block);
        if !block.ends_with('\n') {
            composed.push_str(self.ending.break_after(block.as_bytes()));
        }
        composed
    }
}
