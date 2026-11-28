//! A draft's pins as `draft.toml` keeps them: one `[pins.<template>]` table per pinned template,
//! in the lock's form (`version` only for a version pin, then `commit`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::Draft;
use crate::history::{PinProblem, TemplatePin};
use crate::library::Version;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PinEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    commit: String,
}

/// The tables to store: only a listed template keeps its pin, so a template taken out of the
/// draft leaves no pin behind.
pub(super) fn entries_of(draft: &Draft) -> BTreeMap<String, PinEntry> {
    let listed = draft
        .pins
        .iter()
        .filter(|(name, _)| draft.templates.contains(name));
    listed
        .map(|(name, pin)| (name.clone(), PinEntry::from(pin)))
        .collect()
}

/// The pins the tables hold; a table of a template the draft does not list is refused.
pub(super) fn pins_of(
    templates: &[String],
    entries: BTreeMap<String, PinEntry>,
) -> Result<BTreeMap<String, TemplatePin>, DraftError> {
    let mut pins = BTreeMap::new();
    for (name, entry) in entries {
        if !templates.contains(&name) {
            return Err(DraftError::PinWithoutTemplate(name));
        }
        pins.insert(name.clone(), pin_of(&name, entry)?);
    }
    Ok(pins)
}

impl From<&TemplatePin> for PinEntry {
    fn from(pin: &TemplatePin) -> Self {
        Self {
            version: pin.version().map(Version::to_string),
            commit: pin.commit().to_string(),
        }
    }
}

fn pin_of(template: &str, entry: PinEntry) -> Result<TemplatePin, DraftError> {
    let commit = entry.commit;
    let Some(text) = entry.version else {
        return Ok(TemplatePin::Commit(commit));
    };
    match Version::parse(&text) {
        Ok(version) => Ok(TemplatePin::Version { version, commit }),
        Err(error) => Err(DraftError::InvalidPin {
            template: template.to_string(),
            problem: PinProblem::Version(error),
        }),
    }
}
