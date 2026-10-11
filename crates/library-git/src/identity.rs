//! Who commits when the repository's owner has not configured git.

use git2::{Error, Repository, Signature};

const FALLBACK_NAME: &str = "ctxm";
const FALLBACK_EMAIL: &str = "ctxm@localhost";

/// The repository's configured identity, otherwise a fixed one: writing must work on a machine
/// that never set up git.
pub(crate) fn committer(repository: &Repository) -> Result<Signature<'static>, Error> {
    repository
        .signature()
        .or_else(|_| Signature::now(FALLBACK_NAME, FALLBACK_EMAIL))
}
