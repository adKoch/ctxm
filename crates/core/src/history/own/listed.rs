//! The targets a stored own-fragment list names, read without its checks: a draft or own layer
//! that no longer reads must still be replaceable and removable.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::history::{ProjectError, ProjectFiles};
use crate::library::check_relative;

/// The targets the `[[own]]` entries of the file at `path` name. Only canonical targets are kept,
/// each once with case ignored, since no other could have been stored.
pub(crate) fn listed_targets(
    files: &dyn ProjectFiles,
    path: &str,
) -> Result<Vec<String>, ProjectError> {
    let Some(file) = files.read(path)? else {
        return Ok(Vec::new());
    };
    let text = String::from_utf8(file.bytes).unwrap_or_default();
    let listed: StoredTargets = toml::from_str(&text).unwrap_or_default();
    let mut seen = BTreeSet::new();
    let targets = listed.own.into_iter().map(|entry| entry.target);
    let storable = |target: &String| check_relative(target).is_ok() && seen.insert(folded(target));
    Ok(targets.filter(storable).collect())
}

/// Case ignored, as on macOS and Windows file systems, where these name one file.
pub(crate) fn folded(target: &str) -> String {
    target.to_lowercase()
}

#[derive(Deserialize, Default)]
struct StoredTargets {
    #[serde(default)]
    own: Vec<StoredTarget>,
}

#[derive(Deserialize)]
struct StoredTarget {
    target: String,
}
