//! Whether a template differs from its latest version: the question a release plan answers by
//! refusing with `NothingChanged`, asked here without a version to name.

use super::linked_versions::released_manifest;
use super::review::review_since;
use super::template_files::read_manifest;
use super::ReleasePlanError;
use crate::library::handle::Library;
use crate::library::releases::{Release, TemplateName};
use crate::library::LibraryError;

/// Whether releasing the template now would change a file since `latest`: the same review a
/// release plan holds, so "unversioned" and "a release is accepted" never disagree.
///
/// A template whose links cannot be written as versions (a link to a template never released,
/// links the text cannot hold) is compared as written: its release would be refused, and what
/// the owner changed still shows.
pub(crate) fn changed_since(
    library: Library<'_>,
    template: &TemplateName,
    latest: &Release,
) -> Result<bool, LibraryError> {
    let written = read_manifest(library.store, template)?;
    let manifest = released_or_written(library, template, written)?;
    let review = review_since(library, template, &manifest, Some(latest))?;
    Ok(!review.is_empty())
}

fn released_or_written(
    library: Library<'_>,
    template: &TemplateName,
    written: String,
) -> Result<String, LibraryError> {
    match released_manifest(library, template, &written) {
        Ok(released) => Ok(released),
        Err(ReleasePlanError::Library(error)) => Err(error),
        Err(_) => Ok(written),
    }
}
