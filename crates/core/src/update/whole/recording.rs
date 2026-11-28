//! What a plan of a whole records besides its files: the values after it, how a managed file the
//! whole no longer writes leaves, the changes it adds to the write plan and its identifier's tag.

use std::collections::BTreeMap;

use crate::history::{AppliedTemplate, FileChange, History, OwnFolder, TemplatePin};
use crate::identity::Fingerprint;
use crate::unapply::{finish_taken_out, taken_out_id};

use super::super::files::GiveBack;
use super::super::targets::{Chosen, Downgrade};
use super::super::UpdateRequest;

/// Bumped whenever what is hashed changes; never equal to an update's or an unapply's tag.
const DRAFTED_VERSION: &[u8] = b"ctxm apply draft 1";

pub(crate) enum Recording {
    /// A template added: every template is pinned to the request's commit.
    // Built by `plan_added`, which only the core tests call (retired once they plan with pins).
    #[cfg_attr(not(test), allow(dead_code))]
    Added,
    /// An update, or a template added at its pin (`plan_added_at`): each template at the pin the
    /// plan chose (`choose`, or the project's pins and the added one's).
    Update(Chosen),
    /// A template taken out (ADR-022 §2): its files go as `GiveBack` says, which releases every
    /// one (REQ-009 §6.2), so the template always leaves.
    TakenOut(GiveBack),
    /// A draft applied (ADR-022 §4).
    Drafted(Drafting),
}

/// A draft applied: the draft is the whole setup (REQ-009 §2a.8, TSK-167).
pub(crate) struct Drafting {
    /// How a file of a template or own fragment the draft left out is given back: released, as
    /// a template taken out (TSK-171).
    pub give_back: GiveBack,
    /// Each of the draft's templates at the pin the draft holds for it, in its order.
    pub pins: Vec<AppliedTemplate>,
    /// The own layer stored and the draft removed, written with the plan.
    pub changes: Vec<FileChange>,
}

impl Recording {
    /// How a managed file of a template left out is given back; `None` drops it as an update.
    pub fn give_back(&self) -> Option<GiveBack> {
        match self {
            Self::Added | Self::Update(_) => None,
            Self::TakenOut(give_back) => Some(*give_back),
            Self::Drafted(drafting) => Some(drafting.give_back),
        }
    }

    /// Ends the history after the plan as an unapply ends it, when templates may have left: a
    /// template taken out or dropped by a draft leaves, as none of its files is held (REQ-009
    /// §6.2, TSK-171). Returns the recorded folders to remove when empty.
    pub fn finish(&self, before: &History, history: &mut History) -> Vec<String> {
        match self {
            Self::Added | Self::Update(_) => Vec::new(),
            Self::TakenOut(_) => finish_taken_out(before, history),
            Self::Drafted(_) => finish_taken_out(&listed_first(before, history), history),
        }
    }

    /// The whole's templates, in its order, with the pins the plan records: an update, the ones
    /// it chose; a template added by `plan_added` moves every one to the request's commit; a
    /// draft records the pins it holds; a template taken out leaves the others at the pins they had.
    pub fn pins_after(
        &self,
        before: &History,
        templates: &[String],
        request: &UpdateRequest,
    ) -> Vec<AppliedTemplate> {
        match self {
            Self::TakenOut(_) => kept_pins(before, templates),
            Self::Update(chosen) => chosen.pins.clone(),
            Self::Drafted(drafting) => drafting.pins.clone(),
            Self::Added => pinned_to_request(templates, request),
        }
    }

    /// The moves to an older version an update makes.
    pub fn downgrades(&self) -> Vec<Downgrade> {
        match self {
            Self::Update(chosen) => chosen.downgrades.clone(),
            Self::Added | Self::TakenOut(_) | Self::Drafted(_) => Vec::new(),
        }
    }

    /// The history's values overridden by the request's (ADR-007); a draft's replace them, as
    /// a value the draft does not have is not the project's any more.
    pub fn values_after(
        &self,
        before: &History,
        request: &UpdateRequest,
    ) -> BTreeMap<String, String> {
        let mut values = match self {
            Self::Drafted(_) => BTreeMap::new(),
            Self::Added | Self::Update(_) | Self::TakenOut(_) => before.values.clone(),
        };
        values.extend(request.values.clone());
        values
    }

    /// The changes the plan writes besides the files, their copies and the lock.
    pub fn changes(&self) -> Vec<FileChange> {
        match self {
            Self::Drafted(drafting) => drafting.changes.clone(),
            Self::Added | Self::Update(_) | Self::TakenOut(_) => Vec::new(),
        }
    }

    /// Where the whole's own fragments were read: a draft's from the draft, every other plan's
    /// from the applied layer (`read_own_layer`).
    pub fn own_folder(&self) -> OwnFolder {
        match self {
            Self::Drafted(_) => OwnFolder::Draft,
            Self::Added | Self::Update(_) | Self::TakenOut(_) => OwnFolder::Applied,
        }
    }

    /// The plan's identifier from the update's, under the tag of what it does (ADR-014).
    pub fn identifier(&self, update_id: String) -> String {
        match self {
            Self::Added | Self::Update(_) => update_id,
            Self::TakenOut(_) => taken_out_id(&update_id),
            Self::Drafted(_) => drafted_id(&update_id),
        }
    }
}

/// The templates of `before` the whole keeps, as `before` records them. The whole is `before`'s
/// templates in its order but the one taken out.
fn kept_pins(before: &History, templates: &[String]) -> Vec<AppliedTemplate> {
    let kept = before
        .templates
        .iter()
        .filter(|t| templates.contains(&t.name));
    kept.cloned().collect()
}

/// Each of `templates` pinned to the request's commit.
fn pinned_to_request(templates: &[String], request: &UpdateRequest) -> Vec<AppliedTemplate> {
    let pinned = templates.iter().map(|name| AppliedTemplate {
        name: name.clone(),
        source: request.source.to_string(),
        pin: TemplatePin::Commit(request.commit.to_string()),
    });
    pinned.collect()
}

/// The templates of `history` in its order, then those of `before` it left out: a draft adds
/// templates, and `finish_taken_out` keeps only templates of its `before`.
fn listed_first(before: &History, history: &History) -> History {
    let listed = |name: &str| history.templates.iter().any(|t| t.name == name);
    let left_out = before.templates.iter().filter(|t| !listed(&t.name));
    let templates = history.templates.iter().chain(left_out).cloned();
    History {
        templates: templates.collect(),
        ..History::default()
    }
}

fn drafted_id(update_id: &str) -> String {
    let mut hash = Fingerprint::new(DRAFTED_VERSION);
    hash.text(update_id);
    hash.finish()
}
