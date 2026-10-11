//! The flattened result: one ordered list of entries that apply and the preview both use.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::paths::escaped;
use crate::merge_type::MergeType;

/// One fragment going to one target path. `merge_type` is `None` when no template set one: the
/// handler default applies (ADR-011). `render` opts the fragment into variable rendering
/// (ADR-007; TSK-011). `source` is the template whose settings won.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatEntry {
    pub fragment: String,
    pub target: String,
    pub merge_type: Option<MergeType>,
    pub render: bool,
    pub source: String,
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
