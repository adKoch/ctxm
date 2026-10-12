//! What the review and the question need of one file, whichever command planned it: an apply's
//! `PlannedFile` here, an update's `UpdatedFile` in `commands/update` (ADR-014 §3: every command
//! that changes files reviews them the same way).

use ctxm_core::apply::{ChangeKind, CodeRisk, PlannedFile};
use ctxm_core::handler::Warning;
use ctxm_core::MergeType;

use crate::porcelain::{change_name, marks};

pub trait ReviewedFile {
    fn path(&self) -> &str;
    /// The change's word, the same in the review and in porcelain.
    fn change_word(&self) -> &'static str;
    /// The merge type the review shows; `None` shows "not managed".
    fn shown_merge_type(&self) -> Option<MergeType>;
    fn executable(&self) -> bool;
    /// Whether the change removes the file's executable bit (only an unapply's restore does).
    fn clears_executable(&self) -> bool {
        false
    }
    /// The reasons the review marks the file with `!! CAN RUN CODE`.
    fn marks(&self) -> &[CodeRisk];
    fn warnings(&self) -> &[Warning];
    /// A note under the file line, after its warnings.
    fn note(&self) -> Option<String> {
        None
    }
    /// Whether the file is left with conflicts to resolve.
    fn conflicted(&self) -> bool {
        false
    }
    /// The file before and after, when the change has a diff to show.
    fn diffed(&self) -> Option<Sides<'_>>;
}

/// What a diff compares: the file before and after the command; `None` for an absent side.
pub struct Sides<'a> {
    pub before: Option<&'a [u8]>,
    pub after: Option<&'a [u8]>,
}

impl ReviewedFile for PlannedFile {
    fn path(&self) -> &str {
        &self.path
    }

    fn change_word(&self) -> &'static str {
        change_name(self.change)
    }

    fn shown_merge_type(&self) -> Option<MergeType> {
        self.merge_type.filter(|_| self.change != ChangeKind::Skip)
    }

    fn executable(&self) -> bool {
        self.executable
    }

    fn marks(&self) -> &[CodeRisk] {
        marks(self)
    }

    fn warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// Unchanged and skipped files have no diff.
    fn diffed(&self) -> Option<Sides<'_>> {
        match self.change {
            ChangeKind::Create | ChangeKind::Modify => Some(Sides {
                before: self.before.as_deref(),
                after: Some(&self.content),
            }),
            ChangeKind::Unchanged | ChangeKind::Skip => None,
        }
    }
}
