//! The identifier of an unapply plan: SHA-256 over everything that went into it and everything
//! it writes, as an apply's (ADR-014), with its own version tag so it never equals an apply's or
//! an update's.

use crate::apply::identity::Fingerprint;
use crate::history::WritePlan;

use super::file::Review;
use super::inputs::FileInputs;
use super::UnapplyRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm unapply plan 2";

pub(super) struct UnapplyInputs<'a> {
    pub request: UnapplyRequest<'a>,
    /// The lock before the unapply, as text.
    pub lock_before: &'a str,
    pub files: &'a [Review],
    pub write_plan: &'a WritePlan,
}

pub(super) fn identify(inputs: &UnapplyInputs) -> String {
    let mut hash = Fingerprint::new(IDENTITY_VERSION);
    hash_request(&mut hash, inputs.request);
    hash.text(inputs.lock_before);
    hash.count(inputs.files.len());
    inputs
        .files
        .iter()
        .for_each(|review| hash_file(&mut hash, &review.inputs));
    hash.write_plan(inputs.write_plan);
    hash.finish()
}

fn hash_request(hash: &mut Fingerprint, request: UnapplyRequest) {
    let (kind, name) = match request {
        UnapplyRequest::Template(name) => ("template", name),
        UnapplyRequest::File(path) => ("file", path),
        UnapplyRequest::TakeOriginal(path) => ("take-original", path),
    };
    hash.text(kind);
    hash.text(name);
}

fn hash_file(hash: &mut Fingerprint, file: &FileInputs) {
    hash.text(&file.path);
    hash.project_file(file.current.as_ref());
    hash.bytes(&file.rendered);
    hash.optional_bytes(file.base.as_deref());
    hash.flag(file.base_executable.is_some());
    hash.flag(file.base_executable == Some(true));
}
