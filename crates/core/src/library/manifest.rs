//! The `template.toml` format: what a template holds, before it is checked against the library.
//! The format page with a full example: `wiki/pages/core/library/templates/template-toml.md`.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::error::{EntryProblem, LibraryError};
use super::presets::check_preset_name;
use super::variables::check_names;

// Changing the description in the text: `manifest/description.rs`.
mod description;
mod format;

pub use format::TemplateFormat;

/// A parsed `template.toml`. Nothing here is checked against the library yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Manifest format version (`[template] format`, defaulting to `V1`).
    pub format: TemplateFormat,
    pub description: Option<String>,
    /// `<template>@<commit>` for each source of a join by copy, in copy order (TSK-022); recorded,
    /// never followed (ADR-003). Empty for a template that was not made by copy.
    pub forked_from: Vec<String>,
    pub variables: BTreeMap<String, String>,
    /// Template-local `[presets.<name>]` tables (format `2` only; empty in format `1`).
    pub presets: BTreeMap<String, BTreeMap<String, String>>,
    pub items: Vec<Item>,
}

/// One `[[entry]]`, in the template's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A link as written: `<name>`, or `<name>@<version>` for one released version of the
    /// template (REQ-010 A1.1). Nothing is checked here: flattening and the lineage read it as a
    /// `TemplateReference` (`EntryChecker::link`) and follow the version (`reading.rs`).
    Link(String),
    Fragment(FragmentItem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentItem {
    pub fragment: String,
    pub target: String,
    pub merge_type: Option<String>,
    pub render: bool,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RawHeader {
    format: Option<i64>,
    description: Option<String>,
    forked_from: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RawEntry {
    link: Option<String>,
    fragment: Option<String>,
    target: Option<String>,
    merge_type: Option<String>,
    render: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    #[serde(default)]
    template: RawHeader,
    #[serde(default)]
    variables: BTreeMap<String, String>,
    presets: Option<BTreeMap<String, BTreeMap<String, String>>>,
    #[serde(default, rename = "entry")]
    entries: Vec<RawEntry>,
}

impl Manifest {
    /// Reads the text of `template.toml`; `template` names the template in errors.
    pub fn parse(template: &str, text: &str) -> Result<Self, LibraryError> {
        let raw: RawManifest =
            ::toml::from_str(text).map_err(|error| LibraryError::Unreadable {
                template: template.to_string(),
                message: error.to_string(),
            })?;
        let format = TemplateFormat::parse_optional(template, raw.template.format)?;
        let presets = parse_presets(template, format, raw.presets)?;
        let items = raw
            .entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| entry.into_item(template, index + 1))
            .collect::<Result<_, _>>()?;
        check_names(template, &raw.variables)?;
        Ok(Self {
            format,
            description: raw.template.description,
            forked_from: raw.template.forked_from.unwrap_or_default(),
            variables: raw.variables,
            presets,
            items,
        })
    }
}

fn parse_presets(
    template: &str,
    format: TemplateFormat,
    raw: Option<BTreeMap<String, BTreeMap<String, String>>>,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, LibraryError> {
    let Some(presets) = raw else {
        return Ok(BTreeMap::new());
    };
    if !format.renders_targets() {
        return Err(LibraryError::Unreadable {
            template: template.to_string(),
            message: "`[presets]` requires `[template] format = 2`".to_string(),
        });
    }
    for (name, variables) in &presets {
        check_preset_name(name).map_err(|problem| LibraryError::InvalidPresetName {
            template: template.to_string(),
            name: name.clone(),
            problem,
        })?;
        check_names(template, variables)?;
    }
    Ok(presets)
}

impl RawEntry {
    fn into_item(self, template: &str, number: usize) -> Result<Item, LibraryError> {
        self.classify()
            .map_err(|problem| LibraryError::InvalidEntry {
                template: template.to_string(),
                entry: format!("entry {number}"),
                problem,
            })
    }

    fn classify(self) -> Result<Item, EntryProblem> {
        if self.link.is_some() {
            return self.into_link();
        }
        if self.fragment.is_some() && self.target.is_some() {
            return Ok(Item::Fragment(self.into_fragment()));
        }
        Err(EntryProblem::Incomplete)
    }

    fn into_link(self) -> Result<Item, EntryProblem> {
        match self {
            RawEntry {
                link: Some(link),
                fragment: None,
                target: None,
                merge_type: None,
                render: None,
            } => Ok(Item::Link(link)),
            _ => Err(EntryProblem::LinkWithSettings),
        }
    }

    /// Only called once `classify` has seen both `fragment` and `target`.
    fn into_fragment(self) -> FragmentItem {
        FragmentItem {
            fragment: self.fragment.expect("fragment checked by classify"),
            target: self.target.expect("target checked by classify"),
            merge_type: self.merge_type,
            render: self.render.unwrap_or(false),
        }
    }
}

impl Item {
    /// How errors point at the entry: its number and what it names, as it is. The error that
    /// carries it escapes it with the rest of its message (`LibraryError::InvalidEntry`).
    pub fn label(&self, number: usize) -> String {
        match self {
            Item::Link(name) => format!("entry {number} (link `{name}`)"),
            Item::Fragment(item) => format!("entry {number} (fragment `{}`)", item.fragment),
        }
    }
}
