//! Conflicts of the per-key merge. A conflicting key is written as a placeholder while the rest of
//! the file is merged; the placeholder line is then replaced by diff3-style markers, the same
//! markers the line-based merge writes.

use toml_edit::{Item, Key, Table};

use super::items::fingerprint;
use crate::merge::{line_ending_of, merge_lines, MergeOutcome};

/// The three versions of a key. `None` means the key is absent there.
pub(super) struct Versions<'a> {
    pub base: Option<&'a Item>,
    pub ours: Option<&'a Item>,
    pub theirs: Option<&'a Item>,
}

impl Versions<'_> {
    /// Only plain values fit on one `key = value` line; a table or an array of tables does not.
    pub fn are_plain_values(&self) -> bool {
        [self.base, self.ours, self.theirs]
            .into_iter()
            .flatten()
            .all(Item::is_value)
    }
}

pub(super) struct Conflicts {
    token: String,
    blocks: Vec<String>,
    unmarkable: bool,
}

impl Conflicts {
    /// `inputs` is the text of the three files: the placeholder is chosen so it appears in none of
    /// them, and a line of the user's can never be mistaken for it.
    pub fn avoiding(inputs: &str) -> Self {
        let mut token = String::from("ctxm-conflict");
        while inputs.contains(&token) {
            token.push('x');
        }
        Self {
            token,
            blocks: Vec::new(),
            unmarkable: false,
        }
    }

    /// Replaces the key's value in `table` with a placeholder and remembers the markers for it.
    pub fn record(&mut self, table: &mut Table, name: &str, block: String) {
        self.blocks.push(block);
        let placeholder = format!("{}-{}", self.token, self.blocks.len() - 1);
        table.insert(name, toml_edit::value(placeholder));
    }

    /// A conflict that cannot be written as key lines: the caller merges lines instead.
    pub fn give_up(&mut self) {
        self.unmarkable = true;
    }

    pub fn gave_up(&self) -> bool {
        self.unmarkable
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// The merged text with each placeholder line replaced by its markers.
    pub fn mark(&self, merged: &str) -> String {
        merged
            .split_inclusive('\n')
            .map(|line| self.block_for(line).unwrap_or(line))
            .collect()
    }

    fn block_for(&self, line: &str) -> Option<&str> {
        let (_, after_token) = line.split_once(&self.token)?;
        let number = after_token.strip_prefix('-')?.split('"').next()?;
        let index: usize = number.parse().ok()?;
        self.blocks.get(index).map(String::as_str)
    }
}

/// `path` is the key as written in the file: dotted keys keep the table names before them.
pub(super) fn marked_block(path: &str, versions: &Versions) -> String {
    format!(
        "<<<<<<< ours\n{}||||||| original\n{}=======\n{}>>>>>>> theirs\n",
        entry_line(path, versions.ours),
        entry_line(path, versions.base),
        entry_line(path, versions.theirs),
    )
}

fn entry_line(path: &str, item: Option<&Item>) -> String {
    item.map_or_else(String::new, |item| {
        format!("{path} = {}\n", fingerprint(item).trim())
    })
}

/// The per-key merge found a conflict it cannot mark (a table or an array of tables), so the whole
/// file merges by lines. `diffy` can merge that clean and drop a side's deletion
/// (`handler-pitfalls.md`), so a clean line merge is not used: the whole file is then one conflict
/// (ADR-004). A conflicted line merge is kept as it is.
pub(super) fn conflicted_by_lines(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    match merge_lines(base, ours, theirs) {
        MergeOutcome::Clean(_) => MergeOutcome::Conflicted(whole_file_conflict(base, ours, theirs)),
        conflicted => conflicted,
    }
}

/// Markers around the three whole texts, each marker on its own line in the file's line ending
/// (`line-merge/conflict-markers.md`); ours stays byte for byte, a side without a final line
/// break gets one before the marker after it.
// The same shape as the JSON update's (`json/update/fallback.rs`, TSK-115): a shared copy needs
// files outside TSK-119's scope, so it is a proposed correction.
fn whole_file_conflict(base: &str, ours: &str, theirs: &str) -> String {
    let line_ending = line_ending_of(ours);
    let eol = line_ending.as_str();
    let mut text = format!("<<<<<<< ours{eol}");
    let sections = [
        (ours, "||||||| original"),
        (base, "======="),
        (theirs, ">>>>>>> theirs"),
    ];
    for (side, marker) in sections {
        text.push_str(side);
        if !side.is_empty() && !side.ends_with('\n') {
            text.push_str(line_ending.break_after(side.as_bytes()));
        }
        text.push_str(marker);
        text.push_str(eol);
    }
    text
}

/// The key as the file would write it, quoted when it needs to be.
pub(super) fn written(name: &str) -> String {
    Key::new(name).display_repr().into_owned()
}
