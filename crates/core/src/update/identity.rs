//! The identifier of an update plan: SHA-256 over everything that went into it and everything it
//! writes, as an apply's (ADR-014), with its own version tag so it never equals an apply's.

use std::collections::BTreeMap;

use crate::apply::fragments::RenderedFragment;
use crate::apply::identity::Fingerprint;
use crate::history::{ProjectFile, WritePlan};

use super::files::{FileInputs, Review};
use super::UpdateRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm update plan 1";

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
    hash_project_file(hash, file.current.as_ref());
    hash.flag(file.stored_rendered.is_some());
    if let Some(rendered) = &file.stored_rendered {
        hash.bytes(rendered);
    }
    hash_project_file(hash, file.combined_onto.as_ref());
}

fn hash_project_file(hash: &mut Fingerprint, file: Option<&ProjectFile>) {
    hash.flag(file.is_some());
    if let Some(file) = file {
        hash.flag(file.executable);
        hash.bytes(&file.bytes);
    }
}
