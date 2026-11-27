//! The last step of a release: the two references that make it seen. The tag comes first, and
//! only as a new one, so a tag of that name made since the checks is refused and never replaced;
//! then the branch chosen at the checks moves, and only from the commit the release was built
//! on, so a commit made since stops the release as `Stale`. A failure of the branch takes the
//! new tag away again: either both references moved, or neither did, or the answer says that
//! the tag is left. Nothing here reads `HEAD` or refuses anything the checks could have seen.

use ctxm_core::library::{NewRelease, ReleaseError, WriteError};
use git2::{ErrorCode, Oid, Reference, Repository};

use super::super::failed;

/// What the references are set to: the tag to the tag object, the branch from the parent to the
/// release's commit.
pub(super) struct Publication<'a> {
    pub release: &'a NewRelease,
    /// The full name of the branch checked out at the checks (`refs/heads/<name>`).
    pub branch: &'a str,
    /// The tag's name, without `refs/tags/`.
    pub tag: &'a str,
    /// The commit's and the tag's message.
    pub message: &'a str,
    pub annotation: Oid,
    pub parent: Oid,
    pub commit: Oid,
}

/// Why the release stopped after its objects were written, and whether its tag is still there.
#[derive(Debug)]
pub(super) struct Stopped {
    /// Boxed: a `ReleaseError` is large, and this travels as an error.
    pub cause: Box<ReleaseError>,
    /// The new tag could not be taken away: it marks the release's commit, on no branch.
    pub tag_left: bool,
}

impl Stopped {
    /// A step before the tag failed, so no tag of this write exists.
    pub fn before_the_tag(cause: impl Into<ReleaseError>) -> Self {
        Self {
            cause: Box::new(cause.into()),
            tag_left: false,
        }
    }
}

/// Creates the tag, then moves the branch; on a failure of the branch the tag is taken away.
pub(super) fn publish(
    repository: &Repository,
    publication: &Publication<'_>,
) -> Result<(), Stopped> {
    let tag = create_tag(repository, publication).map_err(Stopped::before_the_tag)?;
    move_branch_or_take_away(repository, publication, tag)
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

/// The branch moves, or the tag `create_tag` made is taken away and the answer says whether
/// that worked.
fn move_branch_or_take_away(
    repository: &Repository,
    publication: &Publication<'_>,
    mut tag: Reference<'_>,
) -> Result<(), Stopped> {
    let Err(cause) = move_branch(repository, publication) else {
        return Ok(());
    };
    let tag_left = take_away(&mut tag).is_err();
    Err(Stopped {
        cause: Box::new(cause),
        tag_left,
    })
}

/// Moves the branch from the parent to the release's commit, as a commit does: libgit2
/// compares the branch with the parent and refuses if it moved.
fn move_branch(repository: &Repository, publication: &Publication<'_>) -> Result<(), ReleaseError> {
    let log = format!("commit: {}", publication.message);
    let moved = repository.reference_matching(
        publication.branch,
        publication.commit,
        true,
        publication.parent,
        &log,
    );
    moved
        .map(drop)
        .map_err(|error| branch_failure(repository, publication, error))
}

/// A branch that moved since the checks is a library changed since it was read; one whose tip
/// cannot be read keeps git's cause.
fn branch_failure(
    repository: &Repository,
    publication: &Publication<'_>,
    error: git2::Error,
) -> ReleaseError {
    if error.code() != ErrorCode::Modified {
        return failed(error).into();
    }
    match repository.refname_to_id(publication.branch) {
        Ok(current) => WriteError::Stale {
            read_at: publication.release.read_at.clone(),
            current: current.to_string(),
        }
        .into(),
        Err(_) => failed(error).into(),
    }
}

/// libgit2 deletes the tag only while it still names this release's tag object. A tag gone or
/// set by someone else since is no tag of this write, so only another failure leaves it.
fn take_away(tag: &mut Reference<'_>) -> Result<(), git2::Error> {
    match tag.delete() {
        Err(error) if matches!(error.code(), ErrorCode::Modified | ErrorCode::NotFound) => Ok(()),
        deleted => deleted,
    }
}

#[cfg(test)]
mod tests;
