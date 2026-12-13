//! A draft's pins and v3 instance tables as `draft.toml` keeps them: `[pins.<template>]` in
//! format 2, and `[[instances]]` in format 3 (with presets, optional pin, and scoped values).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DraftError;
use super::model::{Draft, DraftInstance};
use crate::history::{PinProblem, TemplatePin};
use crate::library::Version;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PinEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    commit: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InstanceEntry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, String>,
}

/// The `[pins.<template>]` tables for format 2 (plain instances only).
pub(super) fn entries_of(draft: &Draft) -> BTreeMap<String, PinEntry> {
    draft
        .instances
        .iter()
        .filter_map(|instance| {
            let pin = instance.pin.as_ref()?;
            Some((instance.name.clone(), PinEntry::from(pin)))
        })
        .collect()
}

/// The `[[instances]]` tables for format 3.
pub(super) fn instance_entries_of(draft: &Draft) -> Vec<InstanceEntry> {
    draft.instances.iter().map(InstanceEntry::from).collect()
}

/// Plain instances from format 1/2 `templates` and `[pins.<template>]`.
pub(super) fn plain_instances_of(
    templates: Vec<String>,
    entries: BTreeMap<String, PinEntry>,
) -> Result<Vec<DraftInstance>, DraftError> {
    let mut pins = BTreeMap::new();
    for (name, entry) in entries {
        if !templates.contains(&name) {
            return Err(DraftError::PinWithoutTemplate(name));
        }
        pins.insert(name.clone(), pin_of(&name, entry)?);
    }
    Ok(templates
        .into_iter()
        .map(|name| {
            let pin = pins.remove(&name);
            DraftInstance::plain(name, pin)
        })
        .collect())
}

/// Structured instances from format 3 `[[instances]]`.
pub(super) fn instances_of(entries: Vec<InstanceEntry>) -> Result<Vec<DraftInstance>, DraftError> {
    entries.into_iter().map(instance_from_entry).collect()
}

fn instance_from_entry(entry: InstanceEntry) -> Result<DraftInstance, DraftError> {
    let pin = match (entry.version.as_deref(), entry.commit) {
        (None, None) => None,
        (version, Some(commit)) => Some(TemplatePin::from_stored(version, commit).map_err(
            |problem| DraftError::InvalidPin {
                template: entry.name.clone(),
                problem,
            },
        )?),
        (Some(_), None) => {
            return Err(DraftError::InvalidPin {
                template: entry.name,
                problem: PinProblem::NotAFullCommitId(String::new()),
            });
        }
    };
    Ok(DraftInstance {
        name: entry.name,
        presets: entry.presets,
        pin,
        values: entry.values,
    })
}

impl From<&TemplatePin> for PinEntry {
    fn from(pin: &TemplatePin) -> Self {
        Self {
            version: pin.version().map(Version::to_string),
            commit: pin.commit().to_string(),
        }
    }
}

impl From<&DraftInstance> for InstanceEntry {
    fn from(instance: &DraftInstance) -> Self {
        Self {
            name: instance.name.clone(),
            presets: instance.presets.clone(),
            version: instance
                .pin
                .as_ref()
                .and_then(|pin| pin.version().map(Version::to_string)),
            commit: instance.pin.as_ref().map(|pin| pin.commit().to_string()),
            values: instance.values.clone(),
        }
    }
}

fn pin_of(template: &str, entry: PinEntry) -> Result<TemplatePin, DraftError> {
    TemplatePin::from_stored(entry.version.as_deref(), entry.commit).map_err(|problem| {
        DraftError::InvalidPin {
            template: template.to_string(),
            problem,
        }
    })
}
