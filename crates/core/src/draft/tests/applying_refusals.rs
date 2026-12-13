//! TSK-167 review: a draft without templates is never applied, and an applied own layer that
//! lost its settings is a broken history, never an empty layer.

use crate::library::Library;
use std::collections::BTreeMap;

use super::applying_setup::{game_setup, new_project};
use super::preview_library::{builtins, library, C1};
use super::project_with;
use crate::apply::ApplyError;
use crate::draft::{plan_draft, start_draft, PreviewError, PreviewRequest};
use crate::history::{FileChange, HistoryError, ProjectFiles, WritePlan, OWN_LAYER_PATH};
use crate::update::{plan_update, UpdateError, UpdateRequest};

#[test]
fn a_draft_without_templates_is_refused_saying_it_needs_one() {
    let mut draft = game_setup();
    draft.instances.clear();
    let project = project_with(&draft);
    let project_builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: C1,
        project: &project_builtins,
    };

    let error = plan_draft(Library::of(&library()), &project, &request).unwrap_err();

    assert_eq!(error, PreviewError::NoTemplate);
    assert_eq!(error.to_string(), "a draft needs at least one template");
}

#[test]
fn a_lock_marking_own_files_without_own_toml_is_a_broken_history() {
    let mut project = new_project();
    let removal = WritePlan::new(vec![FileChange::remove(OWN_LAYER_PATH)]).unwrap();
    project.write_all(&removal).unwrap();
    let (project_builtins, no_values) = (builtins(), BTreeMap::new());
    let request = UpdateRequest {
        template: "game-code",
        source: "local",
        commit: C1,
        values: &no_values,
        project: &project_builtins,
    };

    let update = plan_update(Library::of(&library()), &project, &request).unwrap_err();
    let start = start_draft(&project, C1).unwrap_err();

    let missing =
        |error: &HistoryError| matches!(error, HistoryError::MissingCopy { copy: "own", .. });
    assert!(matches!(&update, UpdateError::Plan(ApplyError::History(e)) if missing(e)));
    assert!(missing(&start), "{start:?}");
}
