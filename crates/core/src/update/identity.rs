//! The identifier of an update plan: SHA-256 over everything that went into it and everything it
//! writes, as an apply's (ADR-014), with its own version tag so it never equals an apply's.

use std::collections::BTreeMap;

use crate::apply::fragments::RenderedFragment;
use crate::apply::identity::Fingerprint;
use crate::history::WritePlan;

use super::files::{FileInputs, Review};
use super::UpdateRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
/// 2: every template of the project is updated as one whole (ADR-022), so a 0.6 identifier is
/// never accepted.
const IDENTITY_VERSION: &[u8] = b"ctxm update plan 2";

pub(super) struct UpdateInputs<'a> {
    pub request: &'a UpdateRequest<'a>,
    /// The lock before the update, as text.
    pub lock_before: &'a str,
    pub values: &'a BTreeMap<String, String>,
    pub fragments: &'a [RenderedFragment],
    pub files: &'a [Review],
    pub write_plan: &'a WritePlan,
}

pub(super) fn identify(inputs: &UpdateInputs) -> String {
    let mut hash = Fingerprint::new(IDENTITY_VERSION);
    hash.request(&inputs.request.as_apply());
    hash.text(inputs.lock_before);
    hash.values(inputs.values);
    hash.count(inputs.fragments.len());
    inputs.fragments.iter().for_each(|part| hash.fragment(part));
    hash.count(inputs.files.len());
    inputs
        .files
        .iter()
        .for_each(|review| hash_file(&mut hash, &review.inputs));
    hash.write_plan(inputs.write_plan);
    hash.finish()
}

fn hash_file(hash: &mut Fingerprint, file: &FileInputs) {
    hash.text(&file.path);
    hash.project_file(file.current.as_ref());
    hash.optional_bytes(file.stored_rendered.as_deref());
    hash.project_file(file.combined_onto.as_ref());
}
