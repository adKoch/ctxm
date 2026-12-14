//! What a project's templates say about versions (REQ-010 §2.5, f, g; behaviour
//! `check-project-versions`): a template never released, a newer version of one the project
//! uses, a link to an older version, and the clash of two pins writing one entry, grouped per
//! pair of pins. Each template is read at the pin the project recorded, never as the library is
//! now. Pure: the library is only read.
//! The page: `wiki/pages/core/history/status-and-diff/versions.md`.

mod error;
mod older_links;
mod release_state;
mod warning;

#[cfg(test)]
mod tests;

pub use error::ProjectVersionsError;
pub use warning::ProjectWarning;

use crate::history::{check_version_pins, AppliedTemplate};
use crate::library::{
    clashes_of_instances, group_clashes, read_listed_once, ClashContext, ClashGroup, ClashInstance,
    Library,
};
use crate::update::listed_at_pins;

/// The version facts of a project, warnings in the order of its templates and clashes in the
/// order their entries are flattened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectVersions {
    pub warnings: Vec<ProjectWarning>,
    pub clashes: Vec<ClashGroup>,
}

/// The version facts of `templates`, as the lock lists them. A version pin whose release moved
/// or is gone is refused first: a released version never changes.
pub fn project_versions(
    library: Library<'_>,
    templates: &[AppliedTemplate],
) -> Result<ProjectVersions, ProjectVersionsError> {
    read_listed_once(library, |library| versions_listed(library, templates))
}

/// The version facts, each question about releases asked of `library.releases`.
fn versions_listed(
    library: Library<'_>,
    templates: &[AppliedTemplate],
) -> Result<ProjectVersions, ProjectVersionsError> {
    check_version_pins(library.releases, templates)?;
    let listed = listed_at_pins(library, templates)?;
    let mut warnings = Vec::new();
    for (template, read) in templates.iter().zip(&listed) {
        warnings.extend(release_state::warning_of(library, template)?);
        warnings.extend(older_links::warnings_of(library, read, &template.label())?);
    }
    let instances: Vec<ClashInstance<'_>> = listed
        .iter()
        .zip(templates)
        .map(|(entry, template)| ClashInstance {
            listed: entry,
            presets: &template.presets,
            values: &template.values,
        })
        .collect();
    let found = clashes_of_instances(library, &instances, ClashContext::default())?;
    Ok(ProjectVersions {
        warnings,
        clashes: group_clashes(found),
    })
}
