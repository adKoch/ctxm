//! The clashes of a project, one group per pair of pins (main's decision, from 4B's inspection):
//! the pair is named once, its entries under it.

use crate::library::{named_pin, remedied, Clash, LayerPin, Remedy};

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
        let replaced = named_pin(&self.template, &self.replaced, None);
        let used = named_pin(&self.template, &self.used, None);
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
pub(super) fn group(found: Vec<Clash>) -> Vec<ClashGroup> {
    let mut groups: Vec<ClashGroup> = Vec::new();
    for clash in found {
        let entry = ClashEntry {
            fragment: clash.fragment.clone(),
            target: clash.target.clone(),
        };
        match groups.iter_mut().find(|group| group.is_pair_of(&clash)) {
            Some(group) => group.entries.push(entry),
            None => groups.push(ClashGroup::starting_with(clash, entry)),
        }
    }
    groups
}

impl ClashGroup {
    fn is_pair_of(&self, clash: &Clash) -> bool {
        self.template == clash.template
            && self.replaced == clash.replaced
            && self.used == clash.used
    }

    fn starting_with(clash: Clash, entry: ClashEntry) -> Self {
        Self {
            template: clash.template,
            replaced: clash.replaced,
            used: clash.used,
            removed_by: clash.removed_by,
            entries: vec![entry],
        }
    }
}
