//! The identifier of an unapply plan: SHA-256 over everything that went into it and everything
//! it writes, as an apply's (ADR-014), with its own version tag so it never equals an apply's or
//! an update's.

use crate::history::WritePlan;
use crate::identity::Fingerprint;

use super::file::Review;
use super::inputs::FileInputs;
use super::UnapplyRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm unapply plan 2";

/// One template taken out of several, planned as the update of the others (ADR-022 §2).
const TAKEN_OUT_VERSION: &[u8] = b"ctxm unapply plan 3";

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
    let label;
    let (kind, name) = match request {
        UnapplyRequest::Template(name) => ("template", name),
        UnapplyRequest::Instance(instance) => {
            label = instance.label();
            ("template", label.as_str())
        }
        UnapplyRequest::Everything => ("everything", ""),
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
    // Only an own part kept as plain text adds bytes, so a project without a layer hashes no
    // more here. A 0.6 plan's identifier still differs from a v0.6.0 build's, for another cause.
    if let Some(plain) = &file.plain {
        hash.bytes(plain);
    }
}

/// The identifier of a template taken out: the update's under the unapply's tag, so it never
/// equals an update's (ADR-014). 3: one template taken out of several (ADR-022 §2); unapplying
/// the last one keeps tag 2.
pub(crate) fn taken_out_id(update_id: &str) -> String {
    let mut hash = Fingerprint::new(TAKEN_OUT_VERSION);
    hash.text(update_id);
    hash.finish()
}
