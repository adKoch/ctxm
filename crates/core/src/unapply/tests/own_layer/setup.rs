//! A project applied from a draft of `taking_out`'s templates with an own layer: a rendered
//! CLAUDE.md section on top of the owner's file and a rule file only the layer writes.

use super::super::taking_out::setup::{builtins, library};
use super::super::unapplying;
use crate::draft::{compose_draft, plan_draft, Draft, DraftInstance, OwnFragment, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::library::Library;
use crate::unapply::{UnapplyPlan, UnapplyRequest};
use crate::MergeType;

pub const OWN_RULE: &str = ".claude/rules/project.md";

/// The owner's CLAUDE.md with the draft of `templates` and the own layer applied.
pub fn applied(templates: &[&str]) -> MemoryProject {
    let mut project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let draft = Draft {
        instances: templates
            .iter()
            .map(|name| DraftInstance::plain(*name, None))
            .collect(),
        values: [("team".to_string(), "core".to_string())].into(),
        commit: "c1c1".to_string(),
        own: vec![
            own(
                "CLAUDE.md",
                b"# Project\n\nOur rules for {{ project.name }}, {{ team }}.\n",
            ),
            own(OWN_RULE, b"Project rule.\n"),
        ],
    };
    project
        .write_all(&compose_draft(&project, &draft).unwrap())
        .unwrap();
    let project_builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1c1",
        project: &project_builtins,
    };
    let plan = plan_draft(Library::of(&library()), &project, &request).unwrap();
    project.write_all(plan.plan().write_plan()).unwrap();
    project
}

fn own(target: &str, content: &[u8]) -> OwnFragment {
    OwnFragment {
        target: target.to_string(),
        merge_type: Some(MergeType::MarkdownMerge),
        render: true,
        content: content.to_vec(),
    }
}

/// `request` planned and written.
pub fn unapplied(project: &mut MemoryProject, request: UnapplyRequest) -> UnapplyPlan {
    let plan = unapplying(project, request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    plan
}
