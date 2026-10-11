//! The `template.toml` format: what a template holds, before it is checked against the library.
//! The format page with a full example: `wiki/pages/core/library/template-toml.md`.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::error::{EntryProblem, LibraryError};

/// A parsed `template.toml`. Nothing here is checked against the library yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub description: Option<String>,
    /// `<template>@<commit>`, set by join by copy (TSK-012); recorded, never followed (ADR-003).
    pub forked_from: Option<String>,
    pub variables: BTreeMap<String, String>,
    pub items: Vec<Item>,
}

/// One `[[entry]]`, in the template's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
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
    description: Option<String>,
    forked_from: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RawEntry {
    link: Option<String>,
    fragment: Option<String>,
    target: Option<String>,
    merge_type: Option<String>,
    #[serde(default)]
    render: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    #[serde(default)]
    template: RawHeader,
    #[serde(default)]
    variables: BTreeMap<String, String>,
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
        let items = raw
            .entries
            .into_iter()
            .enumerate()
            .map(|(index, entry)| entry.into_item(template, index + 1))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            description: raw.template.description,
            forked_from: raw.template.forked_from,
            variables: raw.variables,
            items,
        })
    }
}

impl RawEntry {
    fn into_item(self, template: &str, number: usize) -> Result<Item, LibraryError> {
        match self {
            RawEntry {
                link: Some(link),
                fragment: None,
                target: None,
                merge_type: None,
                render: false,
            } => Ok(Item::Link(link)),
            RawEntry {
                link: None,
                fragment: Some(fragment),
                target: Some(target),
                merge_type,
                render,
            } => Ok(Item::Fragment(FragmentItem {
                fragment,
                target,
                merge_type,
                render,
            })),
            _ => Err(LibraryError::InvalidEntry {
                template: template.to_string(),
                entry: format!("entry {number}"),
                problem: EntryProblem::Incomplete,
            }),
        }
    }
}

impl Item {
    /// How errors point at the entry: its number and what it names.
    pub fn label(&self, number: usize) -> String {
        match self {
            Item::Link(name) => format!("entry {number} (link `{name}`)"),
            Item::Fragment(item) => format!("entry {number} (fragment `{}`)", item.fragment),
        }
    }
}
