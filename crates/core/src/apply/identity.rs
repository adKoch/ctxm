//! The identifier of a plan: SHA-256 over everything that went into it and everything it
//! writes, so `--yes` can be held to the exact plan a `--dry-run` showed (ADR-014). A
//! cryptographic hash, because a library that switches content between the dry run and the
//! run must not be able to keep the identifier.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::history::{FileAction, WritePlan};
use crate::library::FlatEntry;

use super::fragments::RenderedFragment;
use super::targets::Target;
use super::ApplyRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
const IDENTITY_VERSION: &[u8] = b"ctxm apply plan 1";

pub(super) struct PlanInputs<'a> {
    pub request: &'a ApplyRequest<'a>,
    pub values: &'a BTreeMap<String, String>,
    pub fragments: &'a [RenderedFragment],
    pub targets: &'a [Target],
    pub write_plan: &'a WritePlan,
}

pub(super) fn identify(inputs: &PlanInputs) -> String {
    let mut hash = Fingerprint::new();
    hash.request(inputs.request);
    hash.values(inputs.values);
    hash.count(inputs.fragments.len());
    inputs.fragments.iter().for_each(|part| hash.fragment(part));
    hash.count(inputs.targets.len());
    inputs.targets.iter().for_each(|target| hash.target(target));
    hash.write_plan(inputs.write_plan);
    hash.finish()
}

/// Every field goes in with its length first, so no two different inputs hash the same bytes.
struct Fingerprint(Sha256);

impl Fingerprint {
    fn new() -> Self {
        let mut fingerprint = Self(Sha256::new());
        fingerprint.bytes(IDENTITY_VERSION);
        fingerprint
    }

    fn request(&mut self, request: &ApplyRequest) {
        let texts = [request.template, request.source, request.commit];
        texts.into_iter().for_each(|text| self.text(text));
        self.text(&request.project.name);
        self.text(&request.project.path);
    }

    fn values(&mut self, values: &BTreeMap<String, String>) {
        self.count(values.len());
        for (name, value) in values {
            self.text(name);
            self.text(value);
        }
    }

    fn fragment(&mut self, part: &RenderedFragment) {
        self.entry(&part.fragment.entry);
        self.flag(part.fragment.executable);
        self.bytes(&part.fragment.bytes);
        self.bytes(&part.rendered);
    }

    fn entry(&mut self, entry: &FlatEntry) {
        self.text(&entry.fragment);
        self.text(&entry.target);
        self.text(entry.merge_type.map_or("", |merge_type| merge_type.name()));
        self.flag(entry.render);
        self.text(&entry.source);
    }

    fn target(&mut self, target: &Target) {
        self.text(&target.path);
        self.flag(target.before.is_some());
        if let Some(before) = &target.before {
            self.flag(before.executable);
            self.bytes(&before.bytes);
        }
    }

    fn write_plan(&mut self, plan: &WritePlan) {
        self.count(plan.changes().len());
        for change in plan.changes() {
            self.text(&change.path);
            match &change.action {
                FileAction::Write { bytes, executable } => {
                    self.flag(*executable);
                    self.bytes(bytes);
                }
                FileAction::Remove => self.text("remove"),
            }
        }
    }

    fn text(&mut self, text: &str) {
        self.bytes(text.as_bytes());
    }

    fn flag(&mut self, flag: bool) {
        self.0.update([u8::from(flag)]);
    }

    fn count(&mut self, count: usize) {
        self.0.update((count as u64).to_le_bytes());
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.count(bytes.len());
        self.0.update(bytes);
    }

    fn finish(self) -> String {
        let digest = self.0.finalize();
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
