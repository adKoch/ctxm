//! The flattened result: one ordered list of entries that apply and the preview both use, and
//! how entries for the same fragment and target settle into it.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use super::paths::escaped;
use super::reading::ReadFrom;
use crate::merge_type::MergeType;

/// One fragment going to one target path. `merge_type` is `None` when no template set one: the
/// handler default applies (ADR-011). `render` opts the fragment into variable rendering
/// (ADR-007; TSK-011). `source` is the template whose settings won, or `OWN_LAYER` for the
/// project's own fragment. `read_from` is where every reader of the fragment reads it: a template
/// a versioned link brought is read as at that release (REQ-010 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatEntry {
    pub fragment: String,
    pub target: String,
    pub merge_type: Option<MergeType>,
    pub render: bool,
    pub source: String,
    pub read_from: ReadFrom,
}

/// A template with everything resolved, in apply order. `variables` are the defaults of the
/// template and the templates it links, the outer template winning (ADR-007 precedence); project
/// values are added later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flattened {
    pub template: String,
    pub entries: Vec<FlatEntry>,
    pub variables: BTreeMap<String, String>,
}

impl Flattened {
    /// A readable listing for the preview before applying (ADR-003).
    pub fn preview(&self) -> String {
        let mut text = format!("template {}\n", self.template);
        for entry in &self.entries {
            let _ = writeln!(text, "{}", entry.preview_line());
        }
        for (name, value) in &self.variables {
            let _ = writeln!(text, "variable {} = \"{}\"", escaped(name), escaped(value));
        }
        text
    }
}

impl FlatEntry {
    /// Whether the entry is the project's own (`OWN_LAYER`), not a template's.
    pub fn is_own(&self) -> bool {
        self.source == super::own::OWN_LAYER
    }

    fn preview_line(&self) -> String {
        let merge_type = self
            .merge_type
            .map_or("default", |merge_type| merge_type.name());
        let render = if self.render { ", rendered" } else { "" };
        format!(
            "{} -> {} ({merge_type}{render}) from {}",
            escaped(&self.fragment),
            escaped(&self.target),
            escaped(&self.source)
        )
    }
}

/// An entry on its way to the final list; `own` entries beat linked ones.
pub(super) struct Candidate {
    entry: FlatEntry,
    own: bool,
}

impl Candidate {
    pub(super) fn own(entry: FlatEntry) -> Self {
        Self { entry, own: true }
    }

    pub(super) fn linked(entry: FlatEntry) -> Self {
        Self { entry, own: false }
    }
}

/// Keeps one entry per fragment and target at the place of its first appearance: an own entry
/// beats a linked one, otherwise the later one wins.
pub(super) fn settle(candidates: Vec<Candidate>) -> Vec<FlatEntry> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut winners: HashMap<(String, String), Candidate> = HashMap::new();
    for candidate in candidates {
        let key = (
            candidate.entry.fragment.clone(),
            candidate.entry.target.clone(),
        );
        match winners.get(&key) {
            None => order.push(key.clone()),
            Some(held) if held.own && !candidate.own => continue,
            Some(_) => {}
        }
        winners.insert(key, candidate);
    }
    order
        .into_iter()
        .filter_map(|key| winners.remove(&key))
        .map(|candidate| candidate.entry)
        .collect()
}
