//! The draft the apply scenarios share: game-code and nix, two values and an own layer of a
//! CLAUDE.md section and a rule file only it writes.

use super::preview_library::{planned_at, C1};
use super::{own, project_with};
use crate::draft::{Draft, DraftInstance, DraftPlan};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, FileChange, History, ProjectFiles, WritePlan};

pub(super) fn game_setup() -> Draft {
    Draft {
        instances: vec![
            DraftInstance::plain("game-code", None),
            DraftInstance::plain("nix", None),
        ],
        values: [
            ("engine".to_string(), "unity".to_string()),
            ("team".to_string(), "core".to_string()),
        ]
        .into(),
        commit: C1.to_string(),
        own: vec![
            own("CLAUDE.md", b"# Project\n\nOur rules.\n"),
            own(".claude/rules/project.md", b"Project rule.\n"),
        ],
    }
}

/// A new folder with `game_setup` applied at `C1`.
pub(super) fn new_project() -> MemoryProject {
    let mut project = project_with(&game_setup());
    applied_draft(&mut project, &game_setup(), C1);
    project
}

/// `draft` planned at `commit` and written, as `ctxm apply` will once the owner agrees.
pub(super) fn applied_draft(project: &mut MemoryProject, draft: &Draft, commit: &str) -> DraftPlan {
    let plan = planned_at(project, draft, commit);
    project.write_all(plan.plan().write_plan()).unwrap();
    plan
}

pub(super) const NIX_RULE: &str = ".claude/rules/nix.md";

/// The owner's nix rule file with `game_setup` applied onto it, then a line added by the owner.
pub(super) fn owners_nix_rule_applied_and_edited() -> MemoryProject {
    let mut project = project_with(&game_setup()).with_file(NIX_RULE, "My nix notes.\n");
    applied_draft(&mut project, &game_setup(), C1);
    let edited = project.text(NIX_RULE).unwrap() + "Owner's line.\n";
    let change = FileChange::write(NIX_RULE, edited.into_bytes(), false);
    project
        .write_all(&WritePlan::new(vec![change]).unwrap())
        .unwrap();
    project
}

pub(super) fn history_of(project: &MemoryProject) -> History {
    load_history(project).unwrap().unwrap()
}
