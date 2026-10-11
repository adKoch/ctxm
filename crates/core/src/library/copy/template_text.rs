//! The `template.toml` text of a copy: no links, `forked-from`, merged variables, own entries.

use toml_edit::{value, Array, ArrayOfTables, DocumentMut, Item, Table};

use super::fragments::owned_path;
use super::CopyRequest;
use crate::library::{FlatEntry, Flattened};

pub(super) fn render(flattened: &Flattened, request: &CopyRequest) -> String {
    let mut document = DocumentMut::new();
    document["template"] = Item::Table(header(request));
    if !flattened.variables.is_empty() {
        document["variables"] = Item::Table(variables(flattened));
    }
    if !flattened.entries.is_empty() {
        document["entry"] = Item::ArrayOfTables(entries(flattened, &request.name));
    }
    document.to_string()
}

fn header(request: &CopyRequest) -> Table {
    let sources: Array = request
        .sources
        .iter()
        .map(|source| format!("{source}@{}", request.commit))
        .collect();
    let mut table = Table::new();
    table["forked-from"] = value(sources);
    table
}

fn variables(flattened: &Flattened) -> Table {
    let mut table = Table::new();
    for (name, default) in &flattened.variables {
        table[name.as_str()] = value(default.as_str());
    }
    table
}

fn entries(flattened: &Flattened, template: &str) -> ArrayOfTables {
    let mut tables = ArrayOfTables::new();
    for entry in &flattened.entries {
        tables.push(entry_table(entry, template));
    }
    tables
}

fn entry_table(entry: &FlatEntry, template: &str) -> Table {
    let mut table = Table::new();
    table["fragment"] = value(owned_path(template, &entry.fragment));
    table["target"] = value(entry.target.as_str());
    if let Some(merge_type) = entry.merge_type {
        table["merge-type"] = value(merge_type.name());
    }
    if entry.render {
        table["render"] = value(true);
    }
    table
}
