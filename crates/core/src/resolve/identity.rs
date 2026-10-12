//! The identifier of a resolution plan: SHA-256 over everything that went into it and everything
//! it writes, as an apply's (ADR-014), with its own version tag so it never equals another
//! plan's. The local server writes a resolution only when the plan made again has the reviewed
//! identifier, so a file edited since the review is never overwritten.

use crate::apply::identity::Fingerprint;
use crate::history::{ProjectFile, WritePlan};

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm resolve plan 1";

/// Everything a resolution plan is made of, which its identifier covers.
pub(super) struct ResolveInputs<'a> {
    pub path: &'a str,
    /// The lock before the resolution, as text.
    pub lock_before: String,
    /// The file on disk.
    pub before: Option<ProjectFile>,
    /// The content the user wrote, if any.
    pub content: Option<&'a [u8]>,
    pub write_plan: WritePlan,
}

pub(super) fn identify(inputs: &ResolveInputs) -> String {
    let mut hash = Fingerprint::new(IDENTITY_VERSION);
    hash.text(inputs.path);
    hash.text(&inputs.lock_before);
    hash.project_file(inputs.before.as_ref());
    hash.optional_bytes(inputs.content);
    hash.write_plan(&inputs.write_plan);
    hash.finish()
}
