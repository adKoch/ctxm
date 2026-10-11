//! Nothing is planned that cannot be written; each refusal is a named error.

use super::{go_library, plan_go, plan_template, project_with_claude_md, values};
use crate::apply::ApplyError;
use crate::handler::HandlerError;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{HistoryError, ProjectError, ProjectFiles};
use crate::library::tests::memory_store::MemoryStore;
use crate::MergeType;

fn applied_project() -> MemoryProject {
    let mut project = project_with_claude_md();
    let plan = plan_go(&go_library(), &project).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    project
}

#[test]
fn an_applied_template_points_to_update() {
    let refused = plan_go(&go_library(), &applied_project()).unwrap_err();

    assert_eq!(refused, ApplyError::AlreadyApplied("go".to_string()));
    assert!(refused.to_string().contains("ctxm update"));
}

#[test]
fn a_second_different_template_is_refused() {
    let library = go_library().with_template("rust", super::GO_TEMPLATE);
    let no_values = values(&[]);

    let refused = plan_template(&library, &applied_project(), ("rust", &no_values)).unwrap_err();

    let expected = ApplyError::OtherTemplateApplied {
        applied: "go".to_string(),
        requested: "rust".to_string(),
    };
    assert_eq!(refused, expected);
}

#[test]
fn a_merge_type_the_handler_lacks_is_refused() {
    let template =
        "[[entry]]\nfragment = \"a.toml\"\ntarget = \"Cargo.toml\"\nmerge-type = \"append\"\n";
    let library = MemoryStore::default()
        .with_template("t", template)
        .with_fragment_bytes("a.toml", b"[a]\n");
    let project = MemoryProject::default().with_file("Cargo.toml", "[package]\n");
    let no_values = values(&[]);

    let refused = plan_template(&library, &project, ("t", &no_values)).unwrap_err();

    let expected = HandlerError::UnsupportedMergeType {
        target: "Cargo.toml".to_string(),
        handler: "toml",
        merge_type: MergeType::Append,
    };
    assert_eq!(refused, ApplyError::Handler(expected));
}

#[test]
fn a_merge_type_the_handler_lacks_is_refused_for_a_new_target_too() {
    let cases = [
        (".claude/settings.json", "toml-merge", "text"),
        ("notes.txt", "markdown-merge", "text"),
        ("Cargo.toml", "append", "toml"),
        ("A.md", "toml-merge", "markdown"),
    ];
    for (target, merge_type, handler) in cases {
        let refused = plan_new_target(target, merge_type);

        let expected = HandlerError::UnsupportedMergeType {
            target: target.to_string(),
            handler,
            merge_type: merge_type.parse().unwrap(),
        };
        assert_eq!(refused, ApplyError::Handler(expected), "{target}");
    }
}

fn plan_new_target(target: &str, merge_type: &str) -> ApplyError {
    let template = format!(
        "[[entry]]\nfragment = \"a\"\ntarget = \"{target}\"\nmerge-type = \"{merge_type}\"\n"
    );
    let library = MemoryStore::default()
        .with_template("t", &template)
        .with_fragment_bytes("a", b"x = 1\n");
    let no_values = values(&[]);
    plan_template(&library, &MemoryProject::default(), ("t", &no_values)).unwrap_err()
}

#[test]
fn a_target_inside_the_history_folder_is_refused() {
    let template = "[[entry]]\nfragment = \"a\"\ntarget = \".ctxm/ctxm.lock\"\n";
    let library = MemoryStore::default()
        .with_template("t", template)
        .with_fragment_bytes("a", b"version = 99\n");
    let no_values = values(&[]);

    let refused = plan_template(&library, &MemoryProject::default(), ("t", &no_values));

    let inside = HistoryError::InsideHistoryFolder(".ctxm/ctxm.lock".to_string());
    assert_eq!(refused.unwrap_err(), ApplyError::History(inside));
}

#[test]
fn two_targets_that_are_one_file_ignoring_case_are_refused() {
    let template = "[[entry]]\nfragment = \"a.md\"\ntarget = \"README.md\"\n\n\
                    [[entry]]\nfragment = \"a.md\"\ntarget = \"readme.md\"\n";
    let library = MemoryStore::default()
        .with_template("t", template)
        .with_fragment_bytes("a.md", b"# A\n");
    let no_values = values(&[]);

    let refused = plan_template(&library, &MemoryProject::default(), ("t", &no_values));

    assert!(
        matches!(refused, Err(ApplyError::History(_))),
        "{refused:?}"
    );
}

#[test]
fn a_target_the_project_refuses_to_read_is_refused() {
    let project = project_with_claude_md().with_symlink(".claude");

    let refused = plan_go(&go_library(), &project).unwrap_err();

    let through = ProjectError::ThroughSymlink(".claude/settings.json".to_string());
    assert_eq!(refused, ApplyError::Project(through));
}
