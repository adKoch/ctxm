//! An entry of an authored template as the template editor's operations answer it: a link, or a
//! fragment with where it lands, how it merges and why the files it writes can run code
//! (ADR-008 §2, ADR-019 §4), as the core's plan marks them.

use ctxm_core::apply::CodeRisk;
use ctxm_core::library::{FragmentItem, Item, PlannedEntry};
use serde::Serialize;

use super::super::template::{known_merge_type, unknown_merge_type};
use super::super::text::Label;
use super::super::ApiError;

/// A planned entry: a link, or a fragment and its placement.
pub enum PlacedEntry {
    Link(Label),
    Fragment(Placement),
}

/// A fragment entry. `ownPath` is the fragment's path below the template's own folder
/// (`local/fragments/<name>/`, ADR-019 §1): what a save sends as a written entry's `path`; none
/// for a fragment kept elsewhere (a hand-made template's).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub fragment: Label,
    pub own_path: Option<Label>,
    pub target: Label,
    pub merge_type: Option<&'static str>,
    pub render: bool,
    pub marks: Vec<&'static str>,
}

/// The entries of the template `template`, numbered from 1 as the core's errors name them.
pub struct Entries<'a> {
    pub template: &'a str,
}

impl Entries<'_> {
    pub fn all(&self, planned: &[PlannedEntry]) -> Result<Vec<PlacedEntry>, ApiError> {
        let numbered = planned.iter().enumerate();
        numbered
            .map(|(index, entry)| self.entry(index + 1, entry))
            .collect()
    }

    fn entry(&self, number: usize, planned: &PlannedEntry) -> Result<PlacedEntry, ApiError> {
        match &planned.item {
            Item::Link(linked) => Ok(PlacedEntry::Link(Label::of(linked))),
            Item::Fragment(fragment) => {
                let merge_type = self.merge_type(number, &planned.item, fragment)?;
                Ok(PlacedEntry::Fragment(Placement {
                    fragment: Label::of(&fragment.fragment),
                    own_path: self.own_path(&fragment.fragment).map(Label::of),
                    target: Label::of(&fragment.target),
                    merge_type,
                    render: fragment.render,
                    marks: planned.risks.iter().copied().map(CodeRisk::name).collect(),
                }))
            }
        }
    }

    /// The core has flattened the template already, so an unknown name is not expected; it is
    /// refused as `getTemplate` refuses it all the same.
    fn merge_type(
        &self,
        number: usize,
        item: &Item,
        fragment: &FragmentItem,
    ) -> Result<Option<&'static str>, ApiError> {
        known_merge_type(fragment.merge_type.as_deref())
            .map_err(|unknown| unknown_merge_type(self.template, item.label(number), unknown))
    }

    fn own_path<'b>(&self, fragment: &'b str) -> Option<&'b str> {
        let below = fragment.strip_prefix(self.template)?.strip_prefix('/')?;
        (!below.is_empty()).then_some(below)
    }
}
