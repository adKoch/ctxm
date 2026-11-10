//! Conflicts of the per-key merge. A conflicting key is written as a placeholder while the rest of
//! the file is merged; the placeholder line is then replaced by diff3-style markers, the same
//! markers the line-based merge writes.

use toml_edit::{Item, Key, Table};

use super::items::fingerprint;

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
/// file merges by lines and stays a conflict: the whole-file conflict shared with the JSON update.
pub(super) use crate::merge::conflicted_by_lines;

/// The key as the file would write it, quoted when it needs to be.
pub(super) fn written(name: &str) -> String {
    Key::new(name).display_repr().into_owned()
}
