//! The pin a template is applied or drafted at (REQ-010 A1.3, A1.4; D7): its latest release, a
//! release it names, or a library commit. A template never released has no latest, so applying
//! or drafting it without a commit is refused, as the owner must release it or pin it on purpose.
//! A name the library holds neither as a template nor as a release is unknown, never unreleased.

use crate::history::TemplatePin;
use crate::library::{
    Library, LibraryError, OpenCommitError, Release, Releases, TemplateName, TemplateReference,
    Version,
};
use crate::update::UpdateTo;

use super::ApplyError;

/// The pin `to` names for `template`. Nothing is written or opened beyond the library's listing
/// and, for a template without releases, its `template.toml` as the library is now.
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
        UpdateTo::Commit(text) => commit_pin(library, template, text),
    }
}

/// The template's releases. A template with none must still be in the library as it is now, or
/// the name is unknown: a typo is never advised to be released.
fn releases_of(library: Library<'_>, template: &str) -> Result<Releases, ApplyError> {
    let releases = Releases::of_template(library.releases, &TemplateName::parse(template)?)?;
    if releases.latest().is_none() && library.store.read_template(template)?.is_none() {
        return Err(unknown_template(template));
    }
    Ok(releases)
}

fn unknown_template(template: &str) -> ApplyError {
    ApplyError::Library(LibraryError::UnknownTemplate {
        template: template.to_string(),
        linked_from: None,
    })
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

/// The commit `text` names for `template`, by its full id: a branch, a tag or a revision names
/// none. A refusal names the template.
pub(crate) fn commit_pin(
    library: Library<'_>,
    template: &str,
    text: &str,
) -> Result<TemplatePin, ApplyError> {
    match library.releases.open_commit(text) {
        Ok(Some(opened)) => Ok(TemplatePin::Commit(opened.commit)),
        Ok(None) => Err(ApplyError::UnknownCommit {
            template: template.to_string(),
            commit: text.to_string(),
        }),
        Err(OpenCommitError::Store(error)) => Err(error.into()),
        Err(ambiguous) => Err(ApplyError::Commit {
            template: template.to_string(),
            error: Box::new(ambiguous),
        }),
    }
}
