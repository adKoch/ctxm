//! TSK-167: after a draft is applied, its own layer is a managed part of the project: an update
//! keeps it on top, and status reports its files as written by ctxm.

use crate::library::Library;
use std::collections::BTreeMap;

use super::applying_setup::new_project;
use super::preview_library::{builtins, library_moved_on, C2};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::status::{project_status, FileState};
use crate::update::{plan_update, UpdateChange, UpdatePlan, UpdateRequest};

const RULE: &str = ".claude/rules/project.md";

pub(super) fn update_to_c2(project: &MemoryProject) -> UpdatePlan {
    let (project_builtins, no_values) = (builtins(), BTreeMap::new());
    let request = UpdateRequest {
        template: "game-code",
        source: "local",
        commit: C2,
        values: &no_values,
        project: &project_builtins,
    };
    plan_update(Library::of(&library_moved_on()), project, &request).unwrap()
}

#[test]
fn an_update_keeps_the_own_parts_on_top_and_the_own_file_unchanged() {
    let mut project = new_project();

    let plan = update_to_c2(&project);
    project.write_all(plan.write_plan()).unwrap();

    let claude = project.text("CLAUDE.md").unwrap();
    let expected =
        "# Game code\n\nUse ECS and tests.\n\n# Nix\n\nUse the flake.\n\n# Project\n\nOur rules.\n";
    assert_eq!(claude, expected);
    let rule = plan.files().iter().find(|file| file.path == RULE).unwrap();
    assert_eq!(rule.change, UpdateChange::Unchanged);
    assert_eq!(project.text(RULE).unwrap(), "Project rule.\n");
    assert_eq!(plan.history().file(RULE).unwrap().templates, ["."]);
}

#[test]
fn status_reports_the_own_files_as_unchanged_before_and_after_an_update() {
    let mut project = new_project();
    let before = project_status(&project).unwrap().unwrap();

    project
        .write_all(update_to_c2(&project).write_plan())
        .unwrap();
    let after = project_status(&project).unwrap().unwrap();

    for status in [before, after] {
        assert!(status
            .files
            .iter()
            .all(|file| file.state == FileState::Unchanged));
    }
}
