//! The flattened result: one ordered list of entries that apply and the preview both use, and
//! how entries for the same fragment and target settle into it.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use super::manifest::TemplateFormat;
use super::paths::escaped;
use super::reading::ReadFrom;
use crate::merge_type::MergeType;
use crate::rendering::{RenderContext, RenderError, Renderer};

/// One fragment going to one target path. `merge_type` is `None` when no template set one: the
/// handler default applies (ADR-011). `render` opts the fragment into variable rendering
/// (ADR-007; TSK-011). `target_format` records whether the entry came from a format-1 (literal
/// target) or format-2 (MiniJinja target expression) template. `source` is the template whose
/// settings won, or `OWN_LAYER` for the project's own fragment. `read_from` is where every reader
/// of the fragment reads it: a template a versioned link brought is read as at that release
/// (REQ-010 §3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatEntry {
    pub fragment: String,
    pub target: String,
    pub merge_type: Option<MergeType>,
    pub render: bool,
    pub target_format: TemplateFormat,
    pub source: String,
    pub read_from: ReadFrom,
}

/// One entry in a target preview (`Flattened::preview_targets`): `entry.target` holds the
/// rendered target when every variable it read was filled, or the raw target expression with
/// `unrendered: true` when a variable was unfilled (for example `project.name` in `ctxm show`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewEntry {
    pub entry: FlatEntry,
    pub unrendered: bool,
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

    /// Renders format-2 `entry.target` expressions using `context` (defaults + presets + values).
    /// Format-1 entries keep their literal target (`unrendered: false`). Format-2 entries whose
    /// target references an unfilled variable keep their raw target expression with
    /// `unrendered: true` instead of failing. Syntax or sandbox errors still return `Err`.
    pub fn preview_targets(
        &self,
        renderer: &Renderer,
        context: &RenderContext,
    ) -> Result<Vec<PreviewEntry>, RenderError> {
        self.entries
            .iter()
            .map(|entry| preview_one(entry, renderer, context))
            .collect()
    }
}

fn preview_one(
    entry: &FlatEntry,
    renderer: &Renderer,
    context: &RenderContext,
) -> Result<PreviewEntry, RenderError> {
    if !entry.renders_target() {
        return Ok(PreviewEntry {
            entry: entry.clone(),
            unrendered: false,
        });
    }
    match renderer.render_target(entry, context) {
        Ok(target) => Ok(PreviewEntry {
            entry: FlatEntry {
                target,
                ..entry.clone()
            },
            unrendered: false,
        }),
        Err(error) if error.has_unfilled() => Ok(PreviewEntry {
            entry: entry.clone(),
            unrendered: true,
        }),
        Err(error) => Err(error),
    }
}

impl FlatEntry {
    /// Whether the entry is the project's own (`OWN_LAYER`), not a template's.
    pub fn is_own(&self) -> bool {
        self.source == super::own::OWN_LAYER
    }

    /// Whether `target` is a format-2 MiniJinja expression rather than a literal path.
    pub fn renders_target(&self) -> bool {
        self.target_format.renders_targets()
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
