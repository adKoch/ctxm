//! An update needs the template applied, and refuses what an apply refuses.

use super::{applied_c1, library_c2, plan_with, values};
use crate::apply::ApplyError;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::HistoryError;
use crate::update::UpdateError;

#[test]
fn a_project_without_a_history_is_refused() {
    let error = plan_with(&library_c2(), &MemoryProject::default(), &values(&[])).unwrap_err();

    assert_eq!(error, UpdateError::NotApplied("go".to_string()));
    assert!(error.to_string().contains("ctxm apply"));
}

#[test]
fn a_value_name_no_template_can_reach_is_refused() {
    let error = plan_with(&library_c2(), &applied_c1(), &values(&[("true", "x")])).unwrap_err();

    assert!(matches!(
        error,
        UpdateError::Plan(ApplyError::History(HistoryError::InvalidValue { .. }))
    ));
}

#[test]
fn a_missing_rendered_copy_is_refused_not_taken_as_an_edit() {
    let mut project = applied_c1();
    let remove = crate::history::FileChange::remove(".ctxm/rendered/CLAUDE.md");
    let plan = crate::history::WritePlan::new(vec![remove]).unwrap();
    crate::history::ProjectFiles::write_all(&mut project, &plan).unwrap();

    let error = plan_with(&library_c2(), &project, &values(&[])).unwrap_err();

    assert!(matches!(
        error,
        UpdateError::Plan(ApplyError::History(HistoryError::MissingCopy { .. }))
    ));
}
