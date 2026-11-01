//! The `template.toml` text of a composed template: `[template]` with the description and
//! `forked-from`, the variables it owns, then its entries in order (links and owned fragments).

use std::collections::BTreeMap;

use toml_edit::{value, Array, ArrayOfTables, DocumentMut, Item, Table, Value};

use super::fragments::owned_path;
use crate::library::{FlatEntry, Manifest};

/// One `[[entry]]` of the new template: a link to a followed source, or an entry of a copied one.
pub(super) enum Planned<'a> {
    Link(&'a str),
    Own(&'a FlatEntry),
}

/// Everything the new `template.toml` says.
pub(super) struct TemplateText<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    /// `"<source>@<commit>"` per copied source, in order.
    pub forked_from: Vec<String>,
    pub variables: BTreeMap<&'a str, &'a str>,
    pub items: Vec<Planned<'a>>,
}

impl TemplateText<'_> {
    pub fn render(&self) -> String {
        let mut document = DocumentMut::new();
        if let Some(table) = self.header() {
            document["template"] = Item::Table(table);
        }
        if !self.variables.is_empty() {
            document["variables"] = Item::Table(self.variable_table());
        }
        if !self.items.is_empty() {
            document["entry"] = Item::ArrayOfTables(self.entries());
        }
        document.to_string()
    }

    fn header(&self) -> Option<Table> {
        if self.description.is_none() && self.forked_from.is_empty() {
            return None;
        }
        let mut table = Table::new();
        if let Some(description) = self.description {
            table["description"] = Item::Value(description_value(description));
        }
        if !self.forked_from.is_empty() {
            let sources: Array = self.forked_from.iter().collect();
            table["forked-from"] = value(sources);
        }
        Some(table)
    }

    fn variable_table(&self) -> Table {
        let mut table = Table::new();
        for (name, default) in &self.variables {
            table[*name] = value(*default);
        }
        table
    }

    fn entries(&self) -> ArrayOfTables {
        let mut tables = ArrayOfTables::new();
        for item in &self.items {
            tables.push(match item {
                Planned::Link(source) => link_table(source),
                Planned::Own(entry) => entry_table(entry, self.name),
            });
        }
        tables
    }
}

/// The description written as a save writes it, so a reader of the file sees the same escapes
/// whether it was given at compose or saved later (TSK-076).
fn description_value(description: &str) -> Value {
    Manifest::description_string(description)
        .parse()
        .expect("a description string is valid TOML")
}

fn link_table(source: &str) -> Table {
    let mut table = Table::new();
    table["link"] = value(source);
    table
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
