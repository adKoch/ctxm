//! The clash warning a plan carries (REQ-010 d): the clashes of the templates the plan read,
//! found from the very list it flattened, grouped per pair of pins as status groups them.

use super::{clashes_listed, group_clashes, ClashGroup};
use crate::library::error::LibraryError;
use crate::library::flatten::Listed;
use crate::library::handle::Library;
use crate::library::reading::ReadFrom;
use crate::library::releases::full_commit_id;

/// The clashes of a plan's templates, or why they could not be read. The plan itself does not
/// depend on them: the warning informs and never decides the write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanClashes {
    Read(Vec<ClashGroup>),
    /// The store could not list or open what finding the clashes (or their remedy) reads.
    Unread(LibraryError),
}

impl PlanClashes {
    /// The clash groups; none when they could not be read.
    pub fn groups(&self) -> &[ClashGroup] {
        match self {
            Self::Read(groups) => groups,
            Self::Unread(_) => &[],
        }
    }

    /// Why the clashes could not be read; `None` when they were.
    pub fn unread(&self) -> Option<&LibraryError> {
        match self {
            Self::Read(_) => None,
            Self::Unread(error) => Some(error),
        }
    }
}

/// The clashes of `listed`, the templates a plan flattened at the library opened at `opened`.
/// A template read as the library is held is read as that commit: it is the commit the project
/// pins it to, so the warning names it as one and a version released there is the same layer.
pub(crate) fn clashes_of_plan(
    library: Library<'_>,
    listed: &[Listed],
    opened: &str,
) -> PlanClashes {
    match read_clashes(library, listed, opened) {
        Ok(groups) => PlanClashes::Read(groups),
        Err(error) => PlanClashes::Unread(error),
    }
}

fn read_clashes(
    library: Library<'_>,
    listed: &[Listed],
    opened: &str,
) -> Result<Vec<ClashGroup>, LibraryError> {
    let at_commits = held_as_commit(library, listed, opened)?;
    Ok(group_clashes(clashes_listed(library, &at_commits)?))
}

fn held_as_commit(
    library: Library<'_>,
    listed: &[Listed],
    opened: &str,
) -> Result<Vec<Listed>, LibraryError> {
    if listed.iter().all(|template| template.from != ReadFrom::Now) {
        return Ok(listed.to_vec());
    }
    let commit = full_commit_id(library.releases, opened)?;
    let at_commit = |template: &Listed| match template.from {
        ReadFrom::Now => Listed {
            name: template.name.clone(),
            from: ReadFrom::Commit(commit.clone()),
        },
        _ => template.clone(),
    };
    Ok(listed.iter().map(at_commit).collect())
}
