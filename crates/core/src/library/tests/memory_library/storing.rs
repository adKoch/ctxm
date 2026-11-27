//! The write side of the in-memory library: storing a release as the versions port's contract
//! says, checking everything before it changes anything.

use super::{released, History, MemoryLibrary};
use crate::library::{
    LibraryStore, NewRelease, Release, ReleaseError, ReleaseWriter, Version, WriteError,
};

impl ReleaseWriter for MemoryLibrary {
    /// Made on a copy of the history that replaces it once everything is stored, so a refusal
    /// or a failure leaves it as it was. The store's clock shows second 0 for every release.
    fn store_release(&self, release: &NewRelease) -> Result<Release, ReleaseError> {
        let mut staged = self.history();
        staged.check_release(release)?;
        self.check_name(release)?;
        staged.commit_manifest(release);
        let stored = released(release.version.clone(), 0, staged.commit());
        staged.mark(release.template.as_str(), stored.clone());
        if let Some(error) = self.failure.take() {
            return Err(error);
        }
        self.history.replace(staged);
        Ok(stored)
    }
}

impl MemoryLibrary {
    fn check_name(&self, release: &NewRelease) -> Result<(), ReleaseError> {
        let template = release.template.as_str();
        let refused = self
            .unusable_names
            .iter()
            .find(|(name, _)| name == template);
        match refused {
            Some((_, reason)) => Err(ReleaseError::UnusableName {
                template: template.to_string(),
                version: release.version.clone(),
                reason: Box::new(reason.clone()),
            }),
            None => Ok(()),
        }
    }
}

impl History {
    fn check_release(&self, release: &NewRelease) -> Result<(), ReleaseError> {
        let (template, version) = (release.template.to_string(), release.version.clone());
        let (read_at, current) = (release.read_at.clone(), self.commit());
        if read_at != current {
            return Err(WriteError::Stale { read_at, current }.into());
        }
        if !self.holds_template(&template) {
            return Err(WriteError::UnknownTemplate(template).into());
        }
        if self.has_release(&template, &version) {
            return Err(ReleaseError::AlreadyReleased { template, version });
        }
        Ok(())
    }

    fn holds_template(&self, template: &str) -> bool {
        let read = self
            .now()
            .read_template(template)
            .expect("a memory store reads");
        read.is_some()
    }

    fn has_release(&self, template: &str, version: &Version) -> bool {
        let mut of_template = self.releases.iter().filter(|(name, _)| name == template);
        of_template.any(|(_, release)| release.version == *version)
    }

    /// Every release is a commit of its own, also when its text equals the stored one.
    fn commit_manifest(&mut self, release: &NewRelease) {
        let changed = self.now().clone();
        let template = release.template.as_str();
        self.commits
            .push(changed.with_template(template, &release.manifest));
    }
}
