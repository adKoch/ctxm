//! The clashes of a project or a plan, one group per pair of pins (main's decision, from 4B's inspection):
//! the pair is named once, its entries under it.

use super::message::{named, remedied};
use super::{Clash, Remedy};
use crate::library::layer::LayerPin;

/// An entry two pins of one template both write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClashEntry {
    pub fragment: String,
    pub target: String,
}

/// Two pins of one template writing the entries listed. `used` is the later layer in link
/// order, whose entries win.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClashGroup {
    pub template: String,
    pub replaced: LayerPin,
    pub used: LayerPin,
    pub removed_by: Option<Remedy>,
    pub entries: Vec<ClashEntry>,
}

impl ClashGroup {
    /// The group's one line, its names escaped: the two pins, how many entries they share, and
    /// the remedy if a release gives one. A project's pin is a version or a commit, never "now".
    pub fn headline(&self) -> String {
        let replaced = named(&self.template, &self.replaced, None);
        let used = named(&self.template, &self.used, None);
        let line = format!(
            "{replaced} and {used} both write {}; {used}, linked later, is used",
            self.shared()
        );
        match &self.removed_by {
            Some(remedy) => format!("{line}; {}", remedied(remedy)),
            None => line,
        }
    }

    fn shared(&self) -> String {
        match self.entries.len() {
            1 => "1 entry".to_string(),
            count => format!("{count} entries"),
        }
    }
}

/// `found` grouped by template and pair of pins, in the order the pairs first appear, each
/// group's entries in the order found.
pub(crate) fn group_clashes(found: Vec<Clash>) -> Vec<ClashGroup> {
    let mut groups: Vec<ClashGroup> = Vec::new();
    for clash in found {
        let (pair, entry) = split(clash);
        match groups.iter_mut().find(|group| group.is_pair_of(&pair)) {
            Some(group) => group.entries.push(entry),
            None => groups.push(ClashGroup {
                entries: vec![entry],
                ..pair
            }),
        }
    }
    groups
}

/// The group a clash would start, its entries still empty, and the clash's entry.
fn split(clash: Clash) -> (ClashGroup, ClashEntry) {
    let Clash {
        template,
        fragment,
        target,
        used,
        replaced,
        removed_by,
    } = clash;
    let pair = ClashGroup {
        template,
        replaced,
        used,
        removed_by,
        entries: Vec::new(),
    };
    (pair, ClashEntry { fragment, target })
}

impl ClashGroup {
    fn is_pair_of(&self, other: &ClashGroup) -> bool {
        self.template == other.template
            && self.replaced == other.replaced
            && self.used == other.used
    }
}
