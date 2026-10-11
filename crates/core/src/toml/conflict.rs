//! Conflicts of the per-key merge. A conflicting key is written as a placeholder while the rest of
//! the file is merged; the placeholder line is then replaced by diff3-style markers, the same
//! markers the line-based merge writes.

use toml_edit::{Item, Key, Table};

use super::items::fingerprint;

const PLACEHOLDER: &str = "ctxm-conflict";

/// The three versions of a key. `None` means the key is absent there.
pub(super) struct Versions<'a> {
    pub base: Option<&'a Item>,
    pub ours: Option<&'a Item>,
    pub theirs: Option<&'a Item>,
}

#[derive(Default)]
pub(super) struct Conflicts {
    blocks: Vec<String>,
}

impl Conflicts {
    /// Replaces the key's value in `table` with a placeholder and remembers the markers for it.
    pub fn record(&mut self, table: &mut Table, name: &str, block: String) {
        self.blocks.push(block);
        let placeholder = format!("{PLACEHOLDER}-{}", self.blocks.len() - 1);
        table.insert(name, toml_edit::value(placeholder));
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
        let at = line.find(PLACEHOLDER)? + PLACEHOLDER.len() + 1;
        let number: usize = line[at..].split('"').next()?.parse().ok()?;
        self.blocks.get(number).map(String::as_str)
    }
}

pub(super) fn marked_block(name: &str, versions: &Versions) -> String {
    let key = Key::new(name);
    format!(
        "<<<<<<< ours\n{}||||||| original\n{}=======\n{}>>>>>>> theirs\n",
        entry_line(&key, versions.ours),
        entry_line(&key, versions.base),
        entry_line(&key, versions.theirs),
    )
}

fn entry_line(key: &Key, item: Option<&Item>) -> String {
    item.map_or_else(String::new, |item| {
        format!("{} = {}\n", key.display_repr(), fingerprint(item).trim())
    })
}
