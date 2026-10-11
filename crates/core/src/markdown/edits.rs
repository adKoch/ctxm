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
    block: String,
    gap: Gap,
}

impl Edit {
    fn insert(at: usize, rank: Rank, block: &str, gap: Gap) -> Self {
        Self {
            rank,
            start: at,
            end: at,
            block: block.to_string(),
            gap,
        }
    }
}

/// How a block is set apart from the text that precedes it once placed.
#[derive(Clone, Copy)]
enum Gap {
    Blank,
    Direct,
    /// A blank line, unless both the preceding line and the block's first line are list items.
    JoinLists,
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
        self.edits.push(Edit::insert(at, rank, block, Gap::Blank));
    }

    /// Like `insert_set_apart`, but a list item joins the list it follows.
    pub fn insert_joining_lists(&mut self, at: usize, rank: Rank, block: &str) {
        let edit = Edit::insert(at, rank, block, Gap::JoinLists);
        self.edits.push(edit);
    }

    /// Replaces `text[start..end]` with the block, which follows the text before `start` directly.
    pub fn replace(&mut self, start: usize, end: usize, block: &str) {
        let mut edit = Edit::insert(start, Rank::Matched, block, Gap::Direct);
        edit.end = end;
        self.edits.push(edit);
    }

    /// Edits that start inside a replaced range are dropped: the replacement is all it holds.
    /// Each block is composed against the output so far, so edits at one offset see each other.
    pub fn apply(mut self) -> String {
        self.edits.sort_by_key(|edit| (edit.start, edit.rank));
        let mut applied = String::with_capacity(self.text.len());
        let mut cursor = 0;
        for edit in &self.edits {
            if edit.start < cursor {
                continue;
            }
            applied.push_str(&self.text[cursor..edit.start]);
            let composed = self.compose(&applied, edit);
            applied.push_str(&composed);
            cursor = edit.end;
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
        if !preceding.is_empty() && !joins_directly(edit.gap, preceding, block) {
            composed.push_str(self.ending.as_str());
        }
        composed.push_str(block);
        if !block.ends_with('\n') {
            composed.push_str(self.ending.break_after(block.as_bytes()));
        }
        composed
    }
}

fn joins_directly(gap: Gap, preceding: &str, block: &str) -> bool {
    match gap {
        Gap::Blank => false,
        Gap::Direct => true,
        Gap::JoinLists => is_list_item(last_line(preceding)) && is_list_item(first_line(block)),
    }
}
