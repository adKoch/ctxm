//! Pinned preset resolution and listing: template-local `[presets.<name>]` overrides a library
//! preset of the same name, and library presets are read from the template's `ReadFrom` commit
//! so pinned templates stay reproducible (REQ-014 §2).

use std::collections::BTreeMap;

use super::error::PresetError;
use super::file::PresetFile;
use super::name::check_preset_list;
use crate::library::handle::Library;
use crate::library::manifest::Manifest;
use crate::library::reading::ReadFrom;
use crate::library::store::LibraryStore;

/// Where a preset definition came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetSource {
    /// Defined in `local/presets/<name>.toml`.
    Library,
    /// Defined in `[presets.<name>]` of the template's `template.toml` (overrides any library
    /// preset of the same name).
    Template,
}

/// Summary of one preset available to a template (for CLI/API listing and Web UI).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetSummary {
    pub name: String,
    pub description: Option<String>,
    pub source: PresetSource,
    pub variables: BTreeMap<String, String>,
}

/// Where presets for one template are looked up: the library, the template's own
/// `[presets.<name>]` tables, and the pinned state (`ReadFrom`) for library-level presets.
pub struct PresetScope<'a> {
    pub library: Library<'a>,
    pub template_presets: &'a BTreeMap<String, BTreeMap<String, String>>,
    pub from: &'a ReadFrom,
}

impl<'a> PresetScope<'a> {
    /// Builds a preset scope from a parsed template manifest and its `ReadFrom` pin.
    pub fn of_manifest(library: Library<'a>, manifest: &'a Manifest, from: &'a ReadFrom) -> Self {
        Self {
            library,
            template_presets: &manifest.presets,
            from,
        }
    }

    /// Resolves and composes `names` in order (later wins). Refuses empty or duplicate lists,
    /// invalid preset names, missing presets, and unreadable preset files.
    pub fn resolve(&self, names: &[String]) -> Result<BTreeMap<String, String>, PresetError> {
        check_preset_list(names)?;
        let content = self.from.open(self.library)?;
        let store = content.store();
        let mut combined = BTreeMap::new();
        for name in names {
            let vars = self.resolve_one(store, name)?;
            combined.extend(vars);
        }
        Ok(combined)
    }

    /// Lists every preset available to the template, sorted by name. A template-local preset
    /// overrides a library preset of the same name.
    pub fn list_available(&self) -> Result<Vec<PresetSummary>, PresetError> {
        let content = self.from.open(self.library)?;
        let store = content.store();
        let mut by_name = self.library_summaries(store)?;
        for (name, variables) in self.template_presets {
            by_name.insert(name.clone(), template_summary(name, variables));
        }
        Ok(by_name.into_values().collect())
    }

    fn resolve_one(
        &self,
        store: &dyn LibraryStore,
        name: &str,
    ) -> Result<BTreeMap<String, String>, PresetError> {
        if let Some(local) = self.template_presets.get(name) {
            return Ok(local.clone());
        }
        let file = read_library_preset(store, name)?;
        Ok(file.variables)
    }

    fn library_summaries(
        &self,
        store: &dyn LibraryStore,
    ) -> Result<BTreeMap<String, PresetSummary>, PresetError> {
        let mut summaries = BTreeMap::new();
        for name in store.list_presets()? {
            if self.template_presets.contains_key(&name) {
                continue;
            }
            let file = read_library_preset(store, &name)?;
            summaries.insert(name.clone(), library_summary(&name, file));
        }
        Ok(summaries)
    }
}

fn read_library_preset(store: &dyn LibraryStore, name: &str) -> Result<PresetFile, PresetError> {
    let Some(text) = store.read_preset(name)? else {
        return Err(PresetError::Unknown {
            name: name.to_string(),
        });
    };
    PresetFile::parse(name, &text)
}

fn library_summary(name: &str, file: PresetFile) -> PresetSummary {
    PresetSummary {
        name: name.to_string(),
        description: file.description,
        source: PresetSource::Library,
        variables: file.variables,
    }
}

fn template_summary(name: &str, variables: &BTreeMap<String, String>) -> PresetSummary {
    PresetSummary {
        name: name.to_string(),
        description: None,
        source: PresetSource::Template,
        variables: variables.clone(),
    }
}
