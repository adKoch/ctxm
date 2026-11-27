//! A template of three fragments meets an existing CLAUDE.md.

use super::{file, go_library, plan_go, project_with_claude_md, text, values};
use crate::apply::ChangeKind;
use crate::history::{
    load_history, read_base, read_rendered, AppliedTemplate, ProjectFiles, TemplatePin,
};
use crate::MergeType;

const CLAUDE_MD_AFTER: &str =
    "# Mine\n\nMy notes.\n\nWritten in go.\n\n# Workflow\n\nPlan first.\n";

#[test]
fn fragments_are_combined_onto_the_existing_file_in_template_order() {
    let plan = plan_go(&go_library(), &project_with_claude_md()).unwrap();

    let claude = file(&plan, "CLAUDE.md");
    assert_eq!(text(&claude.content), CLAUDE_MD_AFTER);
    assert_eq!(
        claude.before.as_deref(),
        Some(&b"# Mine\n\nMy notes.\n"[..])
    );
    assert_eq!(claude.change, ChangeKind::Modify);
    assert_eq!(claude.merge_type, Some(MergeType::MarkdownMerge));
}

#[test]
fn a_new_target_gets_its_fragment_as_it_is_and_has_no_base() {
    let plan = plan_go(&go_library(), &project_with_claude_md()).unwrap();

    let settings = file(&plan, ".claude/settings.json");
    assert_eq!(text(&settings.content), "{}\n");
    assert_eq!(settings.before, None);
    assert_eq!(settings.change, ChangeKind::Create);
    let managed = plan.history().file(".claude/settings.json").unwrap();
    assert!(!managed.has_base);
    assert!(plan.history().file("CLAUDE.md").unwrap().has_base);
}

#[test]
fn the_history_names_the_template_its_commit_and_the_project_values() {
    let plan = plan_go(&go_library(), &project_with_claude_md()).unwrap();

    let template = AppliedTemplate {
        name: "go".to_string(),
        source: "local".to_string(),
        pin: TemplatePin::Commit("c0ffee1".to_string()),
    };
    assert_eq!(plan.history().templates, vec![template]);
    assert_eq!(plan.history().values, values(&[("lang", "go")]));
}

#[test]
fn planning_writes_nothing() {
    let project = project_with_claude_md();

    plan_go(&go_library(), &project).unwrap();

    assert_eq!(project.paths(), vec!["CLAUDE.md"]);
    assert_eq!(project.text("CLAUDE.md").unwrap(), "# Mine\n\nMy notes.\n");
}

#[test]
fn writing_the_plan_leaves_the_files_and_history_it_shows() {
    let mut project = project_with_claude_md();
    let plan = plan_go(&go_library(), &project).unwrap();

    project.write_all(plan.write_plan()).unwrap();

    assert_eq!(project.text("CLAUDE.md").unwrap(), CLAUDE_MD_AFTER);
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(&history, plan.history());
    let claude = history.file("CLAUDE.md").unwrap();
    let base = read_base(&project, claude).unwrap().unwrap();
    assert_eq!(text(&base), "# Mine\n\nMy notes.\n");
    assert_eq!(
        text(&read_rendered(&project, claude).unwrap()),
        CLAUDE_MD_AFTER
    );
}
