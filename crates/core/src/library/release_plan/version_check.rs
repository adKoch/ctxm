//! Whether the version the owner names can be released: the template has no version equal to
//! it, and none that reads as it.

use super::ReleasePlanError;
use crate::library::releases::{Releases, TemplateName};
use crate::library::version::Version;

/// Refuses a version the template has (`AlreadyReleased`), then one that reads as a version it
/// has (`ReadsAsReleased`).
pub(super) fn check_new_version(
    template: &TemplateName,
    version: &Version,
    releases: &Releases,
) -> Result<(), ReleasePlanError> {
    if releases.find(version).is_some() {
        return Err(ReleasePlanError::AlreadyReleased {
            template: template.to_string(),
            version: version.clone(),
        });
    }
    let mut released = releases
        .latest_first()
        .iter()
        .map(|release| &release.version);
    match released.find(|other| reads_alike(other, version)) {
        Some(other) => Err(ReleasePlanError::ReadsAsReleased {
            template: template.to_string(),
            version: version.clone(),
            released: other.clone(),
        }),
        None => Ok(()),
    }
}

/// Two versions read alike when their numbers are equal, a missing third counting as 0, and
/// their suffixes are equal but for case. Their tags would differ only by case, which a
/// filesystem that ignores case takes for one file (`2.1-A`, `2.1-a`), or by a written zero,
/// which an owner reads as one version (`2.1`, `2.1.0`).
fn reads_alike(one: &Version, other: &Version) -> bool {
    one.numbers() == other.numbers() && folded_suffix(one) == folded_suffix(other)
}

/// The suffix in lower case: the written version after its first `-`, since numbers hold none.
fn folded_suffix(version: &Version) -> Option<String> {
    let written = version.to_string();
    let suffix = written.split_once('-').map(|(_, suffix)| suffix);
    suffix.map(str::to_ascii_lowercase)
}
