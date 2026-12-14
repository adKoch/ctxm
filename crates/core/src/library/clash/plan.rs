//! The clash warning a plan carries (REQ-010 d): the clashes of the templates the plan read,
//! found from the very list it flattened, grouped per pair of pins as status groups them.

use super::{clashes_of_instances, group_clashes, ClashContext, ClashGroup, ClashInstance};
use crate::library::error::LibraryError;
use crate::library::flatten::Listed;
use crate::library::handle::Library;
use crate::library::reading::ReadFrom;
use crate::library::releases::full_commit_id;

/// The clashes of a plan's templates, or why they could not be read. The plan itself does not
/// depend on them: the warning informs and never decides the write. No accessor answers the
/// groups alone: a caller matches, so it cannot show "no clash" where they were not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanClashes {
    Read(Vec<ClashGroup>),
    /// The store could not list or open what finding the clashes (or their remedy) reads.
    Unread(LibraryError),
}

/// Inputs for finding the clashes of a plan's template instances.
pub(crate) struct PlanClashRequest<'a> {
    pub instances: &'a [ClashInstance<'a>],
    pub opened: &'a str,
    pub context: ClashContext<'a>,
}

/// The clashes of `request.instances`, the template instances a plan flattened at the library
/// opened at `request.opened`. A template read as the library is held is read as that commit: it
/// is the commit the project pins it to, so the warning names it as one and a version released
/// there is the same layer.
pub(crate) fn clashes_of_plan(library: Library<'_>, request: &PlanClashRequest<'_>) -> PlanClashes {
    match read_clashes(library, request) {
        Ok(groups) => PlanClashes::Read(groups),
        Err(error) => PlanClashes::Unread(error),
    }
}

fn read_clashes(
    library: Library<'_>,
    request: &PlanClashRequest<'_>,
) -> Result<Vec<ClashGroup>, LibraryError> {
    let listed: Vec<Listed> = request
        .instances
        .iter()
        .map(|instance| instance.listed.clone())
        .collect();
    let at_commits = held_as_commit(library, &listed, request.opened)?;
    let instances: Vec<ClashInstance<'_>> = at_commits
        .iter()
        .zip(request.instances)
        .map(|(listed, original)| ClashInstance {
            listed,
            presets: original.presets,
            values: original.values,
        })
        .collect();
    Ok(group_clashes(clashes_of_instances(
        library,
        &instances,
        request.context,
    )?))
}

fn held_as_commit(
    library: Library<'_>,
    listed: &[Listed],
    opened: &str,
) -> Result<Vec<Listed>, LibraryError> {
    // The first template read as held names the pin `opened` is, should it be refused.
    let Some(held) = listed
        .iter()
        .find(|template| template.from == ReadFrom::Now)
    else {
        return Ok(listed.to_vec());
    };
    let commit = full_commit_id(library.releases, &held.name, opened)?;
    let at_commit = |template: &Listed| match template.from {
        ReadFrom::Now => Listed {
            name: template.name.clone(),
            from: ReadFrom::Commit(commit.clone()),
        },
        _ => template.clone(),
    };
    Ok(listed.iter().map(at_commit).collect())
}
