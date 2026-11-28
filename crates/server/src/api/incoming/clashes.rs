//! A plan's clash warning in a reply (REQ-010 d; behaviour `use-two-versions`): the core's
//! `PlanClashes` as the contract's, for `getIncoming` and `getDraftPreview`. The server maps
//! what the plan carries and decides nothing: it finds no clash, orders none and words none.
//! Names and paths come from library files, so each travels as a `Label`.
//! The page: `wiki/pages/server/plan-warnings/README.md`.

use ctxm_core::library::{ClashEntry, ClashGroup, LayerPin, PlanClashes, Remedy};
use serde::Serialize;

use super::super::text::Label;

/// The contract's `PlanClashes`. `Unread` is a fixed word with no field: the store's error can
/// name paths of this machine and stays in the core (network-security rule 3).
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum Clashes {
    Read { groups: Vec<Group> },
    Unread,
}

impl Clashes {
    pub fn of(clashes: &PlanClashes) -> Self {
        match clashes {
            PlanClashes::Read(groups) => Self::Read {
                groups: groups.iter().map(Group::of).collect(),
            },
            PlanClashes::Unread(_) => Self::Unread,
        }
    }
}

/// The contract's `ClashGroup`: two pins of one template and the entries both write.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    template: Label,
    replaced: Pin,
    used: Pin,
    removed_by: Option<RemovedBy>,
    entries: Vec<Entry>,
}

impl Group {
    fn of(group: &ClashGroup) -> Self {
        Self {
            template: Label::of(&group.template),
            replaced: Pin::of(&group.replaced),
            used: Pin::of(&group.used),
            removed_by: group.removed_by.as_ref().map(RemovedBy::of),
            entries: group.entries.iter().map(Entry::of).collect(),
        }
    }
}

/// The contract's `ClashPin`: the core's word for the pin, and the version or the commit that
/// word stands for. A version and a full commit id are plain ASCII, so neither is a `Label`.
#[derive(Debug, PartialEq, Eq, Serialize)]
struct Pin {
    kind: &'static str,
    version: Option<String>,
    commit: Option<String>,
}

impl Pin {
    fn of(pin: &LayerPin) -> Self {
        let (version, commit) = match pin {
            LayerPin::Version(release) => (Some(release.version.to_string()), None),
            LayerPin::Commit(commit) => (None, Some(commit.clone())),
            LayerPin::Now => (None, None),
        };
        Self {
            kind: pin.name(),
            version,
            commit,
        }
    }
}

/// The contract's `ClashRemedy`: each side as `<template>@<version>`, as the `clash` record
/// prints it.
#[derive(Debug, PartialEq, Eq, Serialize)]
struct RemovedBy {
    release: Label,
    links: Label,
}

impl RemovedBy {
    fn of(remedy: &Remedy) -> Self {
        Self {
            release: Label::of(&remedy.release.to_string()),
            links: Label::of(&remedy.links.to_string()),
        }
    }
}

/// The contract's `ClashEntry`: the paths alone. A clash never carries a fragment's content,
/// so a denylisted target needs no withholding here.
#[derive(Debug, PartialEq, Eq, Serialize)]
struct Entry {
    fragment: Label,
    target: Label,
}

impl Entry {
    fn of(entry: &ClashEntry) -> Self {
        Self {
            fragment: Label::of(&entry.fragment),
            target: Label::of(&entry.target),
        }
    }
}

#[cfg(test)]
mod tests;
