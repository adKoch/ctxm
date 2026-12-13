//! The `local/presets/<name>.toml` format: optional `[preset] description` and `[variables]`,
//! unknown keys refused, variable names checked with the same rules as `template.toml`.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::error::PresetError;
use crate::library::variables::problem_with;

/// A parsed library-level preset file (`local/presets/<name>.toml`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PresetFile {
    pub description: Option<String>,
    pub variables: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawPresetHeader {
    description: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPresetFile {
    #[serde(default)]
    preset: RawPresetHeader,
    #[serde(default)]
    variables: BTreeMap<String, String>,
}

impl PresetFile {
    /// Parses `local/presets/<name>.toml`; `name` names the preset in errors.
    pub fn parse(name: &str, text: &str) -> Result<Self, PresetError> {
        let raw: RawPresetFile =
            ::toml::from_str(text).map_err(|error| PresetError::Unreadable {
                name: name.to_string(),
                message: error.to_string(),
            })?;
        check_preset_variables(name, &raw.variables)?;
        Ok(Self {
            description: raw.preset.description,
            variables: raw.variables,
        })
    }
}

fn check_preset_variables(
    preset: &str,
    variables: &BTreeMap<String, String>,
) -> Result<(), PresetError> {
    for name in variables.keys() {
        if let Some(problem) = problem_with(name) {
            return Err(PresetError::InvalidVariable {
                preset: preset.to_string(),
                name: name.clone(),
                problem,
            });
        }
    }
    Ok(())
}
