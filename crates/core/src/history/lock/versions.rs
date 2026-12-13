//! Which format versions are read, and which keys each has: version 1 has no `conflicted` key,
//! versions 1 and 2 no `base_executable`, versions 1 to 3 no `folders`, versions 1 to 4 have
//! `template` where 5 has `templates`, versions 1 to 5 no own layer, versions 1 to 6 no
//! `defaults`, versions 1 to 7 no template `version`, versions 1 to 8 no `ctxm_version`,
//! `presets`, or `[[templates]].values`. A new key is one more row of `added_keys` and one more
//! version read.

use serde::Deserialize;

use super::{unreadable, LockEntry, LockFile, FORMAT_VERSION};
use crate::history::error::HistoryError;
use crate::library::OWN_LAYER;

const READ_VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, FORMAT_VERSION];

/// Read first and leniently, so a lock of a newer format that adds keys is reported as a newer
/// version, not as an invalid file.
pub(super) fn check_version(text: &str) -> Result<(), HistoryError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        version: u32,
    }
    let found: VersionOnly = toml::from_str(text).map_err(|error| unreadable(text, &error))?;
    if READ_VERSIONS.contains(&found.version) {
        return Ok(());
    }
    Err(HistoryError::UnsupportedVersion(found.version))
}

/// Each key is read only from the versions that have it.
pub(super) fn check_version_keys(lock: &LockFile) -> Result<(), HistoryError> {
    check_added_keys(lock)?;
    check_replaced_template(lock)
}

/// A key is read only from the version that added it: `conflicted` from 2, `base_executable`
/// from 3, `folders` from 4, `templates` from 5, the own layer's mark from 6, `defaults` from 7,
/// a template's `version` from 8, and `ctxm_version`, `presets`, and `[[templates]].values` from 9.
fn check_added_keys(lock: &LockFile) -> Result<(), HistoryError> {
    let early = added_keys(lock)
        .into_iter()
        .find(|&(_, since, present)| present && lock.version < since);
    match early {
        Some((key, version, _)) => Err(HistoryError::NeedsVersion { key, version }),
        None => Ok(()),
    }
}

/// Each key that a format version added, that version, and whether the lock holds the key.
fn added_keys(lock: &LockFile) -> [(&'static str, u32, bool); 10] {
    let any_file = |has: fn(&LockEntry) -> bool| lock.files.iter().any(has);
    let own_layer = |entry: &LockEntry| entry.templates.iter().any(|name| name == OWN_LAYER);
    [
        ("conflicted", 2, any_file(|entry| entry.conflicted)),
        (
            "base_executable",
            3,
            any_file(|entry| entry.base_executable.is_some()),
        ),
        ("folders", 4, !lock.folders.is_empty()),
        (
            "templates",
            5,
            any_file(|entry| !entry.templates.is_empty()),
        ),
        (OWN_LAYER, 6, lock.files.iter().any(own_layer)),
        ("defaults", 7, !lock.defaults.is_empty()),
        (
            "version",
            8,
            lock.templates.iter().any(|t| t.version.is_some()),
        ),
        ("ctxm_version", 9, lock.ctxm_version.is_some()),
        (
            "presets",
            9,
            lock.templates.iter().any(|t| !t.presets.is_empty()),
        ),
        (
            "values",
            9,
            lock.templates.iter().any(|t| !t.values.is_empty()),
        ),
    ]
}

/// Version 5 lists a file's templates in `templates`; the single `template` of older versions
/// is not read beside it, so a file never has two answers.
fn check_replaced_template(lock: &LockFile) -> Result<(), HistoryError> {
    let single = lock.files.iter().any(|entry| entry.template.is_some());
    if lock.version >= 5 && single {
        return Err(HistoryError::KeyReplaced {
            key: "template",
            by: "templates",
            version: 5,
        });
    }
    Ok(())
}
