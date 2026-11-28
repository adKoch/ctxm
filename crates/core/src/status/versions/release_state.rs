//! A template's own state against its releases: never released, or a newer version than the
//! one pinned.

use super::ProjectWarning;
use crate::history::{AppliedTemplate, TemplatePin};
use crate::library::{Library, LibraryError, Releases, TemplateName};

/// `Unreleased` for a template with no release, `NewerVersion` for a version pin the latest
/// release outranks, nothing otherwise. A commit pin of a released template names no version
/// to compare, so it has no newer one.
pub(super) fn warning_of(
    library: Library<'_>,
    template: &AppliedTemplate,
) -> Result<Option<ProjectWarning>, LibraryError> {
    let name = TemplateName::parse(&template.name)?;
    let releases = Releases::of_template(library.releases, &name)?;
    let Some(latest) = releases.latest() else {
        return Ok(Some(unreleased(template)));
    };
    Ok(match &template.pin {
        TemplatePin::Version { version, .. } if *version != latest.version => {
            Some(ProjectWarning::NewerVersion {
                template: template.name.clone(),
                pinned: version.clone(),
                latest: latest.version.clone(),
            })
        }
        _ => None,
    })
}

fn unreleased(template: &AppliedTemplate) -> ProjectWarning {
    ProjectWarning::Unreleased {
        template: template.name.clone(),
        commit: template.pin.commit().to_string(),
    }
}
