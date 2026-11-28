//! The hash every plan identifier is made with: SHA-256 over everything that went into a plan and
//! everything it writes, so `--yes` can be held to the exact plan a `--dry-run` showed (ADR-014).
//! A cryptographic hash, because a library that switches content between the dry run and the run
//! must not be able to keep the identifier.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::history::{FileAction, ProjectFile, WritePlan};

/// Every field goes in with its length first, so no two different inputs hash the same bytes.
/// The apply, update, unapply, resolve and release plans hash theirs with it.
pub(crate) struct Fingerprint(Sha256);

impl Fingerprint {
    /// Starts with `version`, the tag of what is hashed and how.
    pub(crate) fn new(version: &[u8]) -> Self {
        let mut fingerprint = Self(Sha256::new());
        fingerprint.bytes(version);
        fingerprint
    }

    pub(crate) fn values(&mut self, values: &BTreeMap<String, String>) {
        self.count(values.len());
        for (name, value) in values {
            self.text(name);
            self.text(value);
        }
    }

    pub(crate) fn write_plan(&mut self, plan: &WritePlan) {
        self.count(plan.changes().len());
        for change in plan.changes() {
            self.text(&change.path);
            match &change.action {
                FileAction::Write { bytes, executable } => {
                    // One byte: 0 plain, 1 executable, 2 plain clearing a bit (only an unapply
                    // writes it, so an apply's or update's identifier is as before).
                    let mode = u8::from(*executable) + 2 * u8::from(change.clears_executable());
                    self.0.update([mode]);
                    self.bytes(bytes);
                }
                FileAction::Remove => self.text("remove"),
            }
        }
        // Only an unapply removes folders, so a plan without any hashes as before.
        let folders = plan.empty_folders();
        if !folders.is_empty() {
            self.text("remove empty folders");
            self.count(folders.len());
            folders.iter().for_each(|folder| self.text(folder));
        }
    }

    /// A file read through the project port, or its absence.
    pub(crate) fn project_file(&mut self, file: Option<&ProjectFile>) {
        self.flag(file.is_some());
        if let Some(file) = file {
            self.flag(file.executable);
            self.bytes(&file.bytes);
        }
    }

    pub(crate) fn optional_bytes(&mut self, bytes: Option<&[u8]>) {
        self.flag(bytes.is_some());
        if let Some(bytes) = bytes {
            self.bytes(bytes);
        }
    }

    pub(crate) fn text(&mut self, text: &str) {
        self.bytes(text.as_bytes());
    }

    pub(crate) fn flag(&mut self, flag: bool) {
        self.0.update([u8::from(flag)]);
    }

    pub(crate) fn count(&mut self, count: usize) {
        self.0.update((count as u64).to_le_bytes());
    }

    pub(crate) fn bytes(&mut self, bytes: &[u8]) {
        self.count(bytes.len());
        self.0.update(bytes);
    }

    pub(crate) fn finish(self) -> String {
        let digest = self.0.finalize();
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}
