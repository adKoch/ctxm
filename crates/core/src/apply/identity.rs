//! The identifier of an apply plan, and the apply parts of what it hashes (`crate::identity`).

use std::collections::BTreeMap;

use crate::history::WritePlan;
use crate::identity::Fingerprint;
use crate::library::FlatEntry;

use super::fragments::RenderedFragment;
use super::targets::Target;
use super::ApplyRequest;

/// Bumped whenever what is hashed changes, so an old identifier never matches a new plan.
/// 2: a template can join a project's templates (ADR-022), so a 0.6 identifier is never accepted;
/// a first apply hashes as in 1.
const IDENTITY_VERSION: &[u8] = b"ctxm apply plan 2";

pub(super) struct PlanInputs<'a> {
    pub request: &'a ApplyRequest<'a>,
    pub values: &'a BTreeMap<String, String>,
    pub fragments: &'a [RenderedFragment],
    pub targets: &'a [Target],
    pub write_plan: &'a WritePlan,
}

pub(super) fn identify(inputs: &PlanInputs) -> String {
    let mut hash = Fingerprint::new(IDENTITY_VERSION);
    hash.request(inputs.request);
    hash.values(inputs.values);
    hash.count(inputs.fragments.len());
    inputs.fragments.iter().for_each(|part| hash.fragment(part));
    hash.count(inputs.targets.len());
    inputs.targets.iter().for_each(|target| hash.target(target));
    hash.write_plan(inputs.write_plan);
    hash.finish()
}

/// What an apply plan hashes beyond the shared fields; the update hashes the same parts.
impl Fingerprint {
    pub(crate) fn request(&mut self, request: &ApplyRequest) {
        let texts = [request.template, request.source, request.commit];
        texts.into_iter().for_each(|text| self.text(text));
        self.text(&request.project.name);
        self.text(&request.project.path);
    }

    pub(crate) fn fragment(&mut self, part: &RenderedFragment) {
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
        self.project_file(target.before.as_ref());
    }
}
