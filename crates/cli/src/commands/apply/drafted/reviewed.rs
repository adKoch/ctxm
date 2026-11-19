//! A file of the draft's plan as the review tells it: an update's file, except that one a
//! dropped template or own part leaves behind says it is no longer managed (TSK-171), as
//! `ctxm draft show` says it.

use ctxm_core::apply::CodeRisk;
use ctxm_core::handler::Warning;
use ctxm_core::history::History;
use ctxm_core::update::UpdatedFile;
use ctxm_core::MergeType;

use crate::commands::apply::reviewed::{ReviewedFile, Sides};
use crate::commands::status::{kept_unmanaged, KEPT_UNMANAGED};

/// A planned file and the history after the plan, which tells whether it stays managed.
pub struct DraftedFile<'a> {
    pub file: &'a UpdatedFile,
    pub after: &'a History,
}

impl DraftedFile<'_> {
    fn left_behind(&self) -> bool {
        let managed = self.after.file(&self.file.path).is_some();
        kept_unmanaged(self.file, managed)
    }
}

impl ReviewedFile for DraftedFile<'_> {
    fn path(&self) -> &str {
        &self.file.path
    }

    fn change_word(&self) -> &'static str {
        self.file.change_word()
    }

    fn shown_merge_type(&self) -> Option<MergeType> {
        self.file.shown_merge_type()
    }

    fn executable(&self) -> bool {
        self.file.executable
    }

    fn marks(&self) -> &[CodeRisk] {
        self.file.marks()
    }

    fn warnings(&self) -> &[Warning] {
        &self.file.warnings
    }

    fn note(&self) -> Option<String> {
        match self.left_behind() {
            true => Some(KEPT_UNMANAGED.to_string()),
            false => self.file.note(),
        }
    }

    fn conflicted(&self) -> bool {
        self.file.conflicted
    }

    fn diffed(&self) -> Option<Sides<'_>> {
        self.file.diffed()
    }
}
