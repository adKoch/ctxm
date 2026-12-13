//! Conversions between the history model and the lock's TOML entries.

use super::{LockEntry, LockFile, LockTemplate, FORMAT_VERSION};
use crate::history::error::HistoryError;
use crate::history::model::{AppliedTemplate, History, ManagedFile};
use crate::history::pin::TemplatePin;
use crate::MergeType;

impl From<History> for LockFile {
    fn from(history: History) -> Self {
        Self {
            version: FORMAT_VERSION,
            ctxm_version: Some(env!("CARGO_PKG_VERSION").to_string()),
            folders: history.folders,
            values: history.values,
            defaults: history.defaults,
            templates: history.templates.into_iter().map(Into::into).collect(),
            files: history.files.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<AppliedTemplate> for LockTemplate {
    fn from(template: AppliedTemplate) -> Self {
        Self {
            name: template.name,
            source: template.source,
            version: template.pin.version().map(ToString::to_string),
            commit: template.pin.commit().to_string(),
            presets: template.presets,
            values: template.values,
        }
    }
}

impl From<ManagedFile> for LockEntry {
    fn from(file: ManagedFile) -> Self {
        Self {
            path: file.path,
            template: None,
            templates: file.templates,
            merge_type: file.merge_type.name().to_string(),
            executable: file.executable,
            base: file.has_base,
            base_executable: file.base_executable,
            conflicted: file.conflicted,
        }
    }
}

impl TryFrom<LockFile> for History {
    type Error = HistoryError;

    fn try_from(lock: LockFile) -> Result<Self, HistoryError> {
        if let Some(version) = &lock.ctxm_version {
            if !AppliedTemplate::is_pin_field(version) {
                return Err(HistoryError::InvalidCtxmVersion(version.clone()));
            }
        }
        let templates = lock
            .templates
            .into_iter()
            .map(AppliedTemplate::try_from)
            .collect::<Result<_, _>>()?;
        let files = lock
            .files
            .into_iter()
            .map(ManagedFile::try_from)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            templates,
            values: lock.values,
            defaults: lock.defaults,
            files,
            folders: lock.folders,
        })
    }
}

impl TryFrom<LockTemplate> for AppliedTemplate {
    type Error = HistoryError;

    fn try_from(template: LockTemplate) -> Result<Self, HistoryError> {
        let pin = pin_of(&template)?;
        Ok(Self {
            name: template.name,
            source: template.source,
            pin,
            presets: template.presets,
            values: template.values,
        })
    }
}

/// A template with a `version` is pinned to that release, at the commit the lock records beside
/// it; one without is pinned to the commit.
fn pin_of(template: &LockTemplate) -> Result<TemplatePin, HistoryError> {
    let commit = template.commit.clone();
    TemplatePin::from_stored(template.version.as_deref(), commit).map_err(|problem| {
        HistoryError::InvalidPin {
            template: template.name.clone(),
            problem,
        }
    })
}

impl TryFrom<LockEntry> for ManagedFile {
    type Error = HistoryError;

    fn try_from(entry: LockEntry) -> Result<Self, HistoryError> {
        let merge_type = entry
            .merge_type
            .parse::<MergeType>()
            .map_err(|_| HistoryError::UnknownMergeType(entry.merge_type))?;
        Ok(Self {
            path: entry.path,
            // After `check_version_keys` an entry has at most one of the two keys.
            templates: entry.template.into_iter().chain(entry.templates).collect(),
            merge_type,
            executable: entry.executable,
            has_base: entry.base,
            base_executable: entry.base_executable,
            conflicted: entry.conflicted,
        })
    }
}
