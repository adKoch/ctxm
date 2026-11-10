//! Helpers shared by the combine and the 3-way merge: placing an item and comparing items.

use toml_edit::{ArrayOfTables, Item, Key, Table};

/// The item as a comparable text. Comments and spacing around a plain value do not count.
/// A table counts with its sub-tables and arrays of tables, which its own text leaves out.
pub(super) fn fingerprint(item: &Item) -> String {
    match item {
        Item::Value(value) => {
            let mut bare = value.clone();
            bare.decor_mut().clear();
            bare.to_string()
        }
        Item::Table(table) => {
            let mut text = table.to_string();
            add_sections(table, &[], &mut text);
            text
        }
        other => other.to_string(),
    }
}

/// `toml_edit` writes a table as its own keys only (dotted ones included): each `[header]` and
/// `[[header]]` below it is added here under its path, so a change there changes the table.
fn add_sections(table: &Table, path: &[&str], text: &mut String) {
    for (name, item) in table.iter() {
        let mut child_path = path.to_vec();
        child_path.push(name);
        match item {
            Item::Table(child) => {
                if !child.is_dotted() {
                    text.push_str(&format!("[{child_path:?}]\n{child}"));
                }
                add_sections(child, &child_path, text);
            }
            Item::ArrayOfTables(tables) => {
                text.push_str(&format!("[[{child_path:?}]]\n{tables}\n"));
            }
            _ => {}
        }
    }
}

/// Puts `item` under `key`. An existing key keeps its place, its comments and, for a plain value,
/// the comment beside it; a new key goes after the last one of the table.
pub(super) fn place(table: &mut Table, key: &Key, item: &Item) {
    let mut item = detached(item);
    keep_value_decor(table.get(key.get()), &mut item);
    match table.get_mut(key.get()) {
        Some(slot) => *slot = item,
        None => {
            separate_from_previous(table, &mut item);
            table.insert_formatted(key, item);
        }
    }
}

/// A new table that arrives without a blank line above it gets one, so it does not stick to the
/// last line of the table before it.
fn separate_from_previous(table: &Table, item: &mut Item) {
    let Item::Table(new_table) = item else {
        return;
    };
    let prefix = new_table.decor().prefix().and_then(|raw| raw.as_str());
    let has_prefix = !prefix.unwrap_or("").is_empty();
    if !table.is_empty() && !has_prefix {
        new_table.decor_mut().set_prefix("\n");
    }
}

fn keep_value_decor(old: Option<&Item>, new: &mut Item) {
    if let (Some(Item::Value(old)), Item::Value(new)) = (old, new) {
        *new.decor_mut() = old.decor().clone();
    }
}

/// A copy without the position it had in its own document: a table placed into another document
/// is written after the tables already there instead of among them.
fn detached(item: &Item) -> Item {
    match item {
        Item::Table(table) => Item::Table(detached_table(table)),
        Item::ArrayOfTables(tables) => Item::ArrayOfTables(detached_array(tables)),
        other => other.clone(),
    }
}

fn detached_table(table: &Table) -> Table {
    let mut copy = Table::new();
    *copy.decor_mut() = table.decor().clone();
    copy.set_implicit(table.is_implicit());
    copy.set_dotted(table.is_dotted());
    for (name, item) in table.iter() {
        if let Some((key, _)) = table.get_key_value(name) {
            copy.insert_formatted(key, detached(item));
        }
    }
    copy
}

fn detached_array(tables: &ArrayOfTables) -> ArrayOfTables {
    let mut copy = ArrayOfTables::new();
    for table in tables.iter() {
        copy.push(detached_table(table));
    }
    copy
}
