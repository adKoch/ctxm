//! The last step of a release: the two references that make it seen. The tag comes first, and
//! only as a new one, so a tag of that name made since the checks is refused and never replaced;
//! then the branch moves, and only from the commit the release was built on, so a commit made
//! since fails the release. A failure of the branch takes the new tag away again: either both
//! references moved, or neither did.

use ctxm_core::library::{NewRelease, ReleaseError, WriteError};
use git2::{ErrorCode, Oid, Reference, Repository};

use super::super::failed;

/// What the references are set to: the tag to the tag object, the branch from the parent to the
/// release's commit.
pub(super) struct Publication<'a> {
    pub release: &'a NewRelease,
    /// The tag's name, without `refs/tags/`.
    pub tag: &'a str,
    /// The commit's and the tag's message.
    pub message: &'a str,
    pub annotation: Oid,
    pub parent: Oid,
    pub commit: Oid,
}

/// Creates the tag, then moves the branch; on a failure of the branch the tag is taken away.
pub(super) fn publish(
    repository: &Repository,
    publication: &Publication<'_>,
) -> Result<(), ReleaseError> {
    let mut tag = create_tag(repository, publication)?;
    move_branch(repository, publication).inspect_err(|_| take_away(&mut tag))
}

/// A tag of this name that appeared since the checks is the version released by someone else.
fn create_tag<'r>(
    repository: &'r Repository,
    publication: &Publication<'_>,
) -> Result<Reference<'r>, ReleaseError> {
    let name = format!("refs/tags/{}", publication.tag);
    let created = repository.reference(&name, publication.annotation, false, publication.message);
    created.map_err(|error| match error.code() {
        ErrorCode::Exists => ReleaseError::AlreadyReleased {
            template: publication.release.template.to_string(),
            version: publication.release.version.clone(),
        },
        _ => failed(error).into(),
    })
}

/// Moves the checked-out branch from the parent to the release's commit, as a commit does:
/// libgit2 compares the branch with the parent and refuses if it moved.
fn move_branch(repository: &Repository, publication: &Publication<'_>) -> Result<(), ReleaseError> {
    let head = repository.head().map_err(failed)?;
    if !head.is_branch() {
        return Err(WriteError::DetachedHead.into());
    }
    let branch = head
        .name()
        .ok_or_else(|| WriteError::Failed("the branch's name is not UTF-8".to_string()))?;
    let log = format!("commit: {}", publication.message);
    let moved =
        repository.reference_matching(branch, publication.commit, true, publication.parent, &log);
    moved.map(drop).map_err(|error| failed(error).into())
}

/// Best effort. libgit2 deletes the tag only while it still names this release's tag object,
/// so a tag that someone else set since is left alone.
fn take_away(tag: &mut Reference<'_>) {
    let _ = tag.delete();
}

#[cfg(test)]
mod tests;
