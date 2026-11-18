//! Composing the plan of an unapply from its files: the history that is left, the write plan and
//! the identifier (ADR-004, ADR-014 §3).

use crate::history::{compose_unapply, freed_folders, render_lock, FileChange, History};

use super::error::UnapplyError;
use super::file::{FileUnapply, Record};
use super::identity::{identify, UnapplyInputs};
use super::plan::UnapplyPlan;
use super::remaining::history_after;
use super::UnapplyRequest;

/// What an unapply did to each file it covers, and what leaves `.ctxm/` with the own layer.
pub(super) struct Unapplied<'a> {
    pub request: UnapplyRequest<'a>,
    pub files: Vec<FileUnapply>,
    /// Empty unless no template is left and the project has an own layer (`own.rs`).
    pub own_leaving: Vec<FileChange>,
}

pub(super) fn compose(before: &History, unapplied: Unapplied) -> Result<UnapplyPlan, UnapplyError> {
    let request = unapplied.request;
    let mut released = Vec::new();
    let mut reviews = Vec::new();
    for file in unapplied.files {
        if let Record::Released(file) = file.record {
            released.push(file);
        }
        reviews.push(file.review);
    }
    let mut history = history_after(before, request, &released);
    let freed = freed_folders(before, history.as_mut());
    let write_plan =
        compose_unapply(history.as_ref(), &released, freed)?.adding(unapplied.own_leaving)?;
    let id = identify(&UnapplyInputs {
        request,
        lock_before: &render_lock(before)?,
        files: &reviews,
        write_plan: &write_plan,
    });
    Ok(UnapplyPlan {
        id,
        files: reviews.into_iter().map(|review| review.file).collect(),
        history,
        write_plan,
    })
}
