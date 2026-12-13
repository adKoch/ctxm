//! The `template.toml` text of an authored template. An edit changes only the description,
//! variables and entries that differ, so comments and layout of what stays are kept (ADR-019 §3);
//! a new template is an edit of the empty text.

use toml_edit::{value, ArrayOfTables, DocumentMut, Item as TomlItem, Table, Value};

use crate::library::{FragmentItem, Item, LibraryError, Manifest};

/// The stored text and its manifest; both empty for a new template.
pub(super) struct Stored<'a> {
    pub text: &'a str,
    pub manifest: &'a Manifest,
}

impl Stored<'_> {
    /// The text that reads back as `wanted`: the stored text edited, else written afresh.
    pub fn edited_to(&self, template: &str, wanted: &Manifest) -> Result<String, LibraryError> {
        let edited = self.edit(wanted);
        if reads_back(template, &edited, wanted) {
            return Ok(edited);
        }
        let fresh = Stored::empty().edit(wanted);
        match reads_back(template, &fresh, wanted) {
            true => Ok(fresh),
            false => Err(unwritable(template)),
        }
    }

    fn empty() -> Stored<'static> {
        Stored {
            text: "",
            manifest: &EMPTY,
        }
    }

    fn edit(&self, wanted: &Manifest) -> String {
        let mut document: DocumentMut = self.text.parse().unwrap_or_default();
        if self.manifest.description != wanted.description {
            set_description(&mut document, wanted.description.as_deref());
        }
        if self.manifest.forked_from != wanted.forked_from {
            set_forked_from(&mut document, &wanted.forked_from);
        }
        if self.manifest.variables != wanted.variables {
            set_variables(&mut document, wanted);
        }
        if self.manifest.items != wanted.items {
            self.set_entries(&mut document, &wanted.items);
        }
        document.to_string()
    }

    /// Each entry that stays keeps its table, comments included; the others are new tables.
    fn set_entries(&self, document: &mut DocumentMut, wanted: &[Item]) {
        if wanted.is_empty() {
            document.remove("entry");
            return;
        }
        let stored = self.stored_tables(document);
        let mut reused = vec![false; stored.len()];
        let mut tables = ArrayOfTables::new();
        for item in wanted {
            let found = (0..stored.len())
                .find(|index| !reused[*index] && self.manifest.items[*index] == *item);
            if let Some(index) = found {
                reused[index] = true;
            }
            tables.push(found.map_or_else(|| entry_table(item), |index| stored[index].clone()));
        }
        keep_order(&mut tables);
        document["entry"] = TomlItem::ArrayOfTables(tables);
    }

    /// The stored `[[entry]]` tables, one per stored item, or none when the text holds its
    /// entries another way (an inline array).
    fn stored_tables(&self, document: &DocumentMut) -> Vec<Table> {
        let tables = document
            .get("entry")
            .and_then(TomlItem::as_array_of_tables)
            .map(|tables| tables.iter().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        match tables.len() == self.manifest.items.len() {
            true => tables,
            false => Vec::new(),
        }
    }
}

static EMPTY: Manifest = Manifest {
    format: crate::library::TemplateFormat::V1,
    description: None,
    forked_from: Vec::new(),
    variables: std::collections::BTreeMap::new(),
    presets: std::collections::BTreeMap::new(),
    items: Vec::new(),
};

fn set_description(document: &mut DocumentMut, description: Option<&str>) {
    let header = header(document);
    match description {
        Some(text) => header.insert("description", TomlItem::Value(description_value(text))),
        None => header.remove("description"),
    };
}

fn set_forked_from(document: &mut DocumentMut, forked_from: &[String]) {
    let header = header(document);
    match forked_from.is_empty() {
        true => header.remove("forked-from"),
        false => header.insert(
            "forked-from",
            value(forked_from.iter().collect::<toml_edit::Array>()),
        ),
    };
}

/// `[template]`, made a table first when it is missing or not a table.
fn header(document: &mut DocumentMut) -> &mut dyn toml_edit::TableLike {
    let is_table_like = document
        .get("template")
        .is_some_and(|item| item.as_table_like().is_some());
    if !is_table_like {
        document.insert("template", TomlItem::Table(Table::new()));
    }
    document["template"]
        .as_table_like_mut()
        .expect("`[template]` is a table now")
}

fn set_variables(document: &mut DocumentMut, wanted: &Manifest) {
    if wanted.variables.is_empty() {
        document.remove("variables");
        return;
    }
    if !document.get("variables").is_some_and(TomlItem::is_table) {
        document.insert("variables", TomlItem::Table(Table::new()));
    }
    let table = document["variables"].as_table_mut().expect("a table now");
    table.retain(|name, _| wanted.variables.contains_key(name));
    for (name, default) in &wanted.variables {
        if table.get(name).and_then(TomlItem::as_str) != Some(default.as_str()) {
            table.insert(name, value(default.as_str()));
        }
    }
}

/// A table parsed from the text has a place in it; a new one follows the table before it. When
/// the kept tables are reordered, every entry takes the first kept place, in array order.
fn keep_order(tables: &mut ArrayOfTables) {
    let places: Vec<usize> = tables.iter().filter_map(Table::position).collect();
    if places.windows(2).all(|pair| pair[0] <= pair[1]) {
        return;
    }
    let first = places.iter().copied().min().unwrap_or_default();
    tables
        .iter_mut()
        .for_each(|table| table.set_position(first));
}

fn entry_table(item: &Item) -> Table {
    let mut table = Table::new();
    match item {
        Item::Link(name) => table["link"] = value(name.as_str()),
        Item::Fragment(fragment) => fill_fragment(&mut table, fragment),
    }
    table
}

fn fill_fragment(table: &mut Table, fragment: &FragmentItem) {
    table["fragment"] = value(fragment.fragment.as_str());
    table["target"] = value(fragment.target.as_str());
    if let Some(merge_type) = &fragment.merge_type {
        table["merge-type"] = value(merge_type.as_str());
    }
    if fragment.render {
        table["render"] = value(true);
    }
}

/// Written as a description save writes it (TSK-076).
fn description_value(description: &str) -> Value {
    Manifest::description_string(description)
        .parse()
        .expect("a description string is valid TOML")
}

fn reads_back(template: &str, text: &str, wanted: &Manifest) -> bool {
    Manifest::parse(template, text).is_ok_and(|read| read == *wanted)
}

fn unwritable(template: &str) -> LibraryError {
    LibraryError::Unreadable {
        template: template.to_string(),
        message: "the template cannot be written so that it reads back as given".to_string(),
    }
}
