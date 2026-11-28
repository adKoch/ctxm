//! The pin a template is applied or drafted at (REQ-010 A1.3, A1.4; D7): its latest release, a
//! release it names, or a library commit. A template never released has no latest, so applying
//! or drafting it without a commit is refused, as the owner must release it or pin it on purpose.

use crate::history::TemplatePin;
use crate::library::{
    Library, LibraryError, OpenCommitError, Release, Releases, TemplateName, TemplateReference,
    Version,
};
use crate::update::UpdateTo;

use super::ApplyError;

/// The pin `to` names for `template`. Nothing is written or opened beyond the library's listing.
pub fn choose_pin(
    library: Library<'_>,
    template: &str,
    to: &UpdateTo,
) -> Result<TemplatePin, ApplyError> {
    match to {
        UpdateTo::Latest => latest_pin(&releases_of(library, template)?, template),
        UpdateTo::Version(version) => {
            version_pin(&releases_of(library, template)?, template, version)
        }
        UpdateTo::Commit(text) => commit_pin(library, text),
    }
}

fn releases_of(library: Library<'_>, template: &str) -> Result<Releases, ApplyError> {
    Ok(Releases::of_template(
        library.releases,
        &TemplateName::parse(template)?,
    )?)
}

fn latest_pin(releases: &Releases, template: &str) -> Result<TemplatePin, ApplyError> {
    match releases.latest() {
        Some(release) => Ok(pinned_to(release)),
        None => Err(ApplyError::NeverReleased(template.to_string())),
    }
}

/// The release of `version`, also an older one; none is `UnknownVersion`.
pub(crate) fn version_pin(
    releases: &Releases,
    template: &str,
    version: &Version,
) -> Result<TemplatePin, ApplyError> {
    match releases.find(version) {
        Some(release) => Ok(pinned_to(release)),
        None => Err(LibraryError::UnknownVersion {
            reference: TemplateReference::at(template, version.clone())?,
            linked_from: None,
        }
        .into()),
    }
}

pub(crate) fn pinned_to(release: &Release) -> TemplatePin {
    TemplatePin::Version {
        version: release.version.clone(),
        commit: release.commit.clone(),
    }
}

/// The commit `text` names, by its full id: a branch, a tag or a revision names none.
pub(crate) fn commit_pin(library: Library<'_>, text: &str) -> Result<TemplatePin, ApplyError> {
    match library.releases.open_commit(text) {
        Ok(Some(opened)) => Ok(TemplatePin::Commit(opened.commit)),
        Ok(None) => Err(ApplyError::UnknownCommit(text.to_string())),
        Err(OpenCommitError::Store(error)) => Err(error.into()),
        Err(ambiguous) => Err(ApplyError::Commit(Box::new(ambiguous))),
    }
}
