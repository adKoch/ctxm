//! Variables come from template defaults and project values (ADR-007).

use super::{file, go_library, plan_go, plan_template, project_with_claude_md, text, values};
use crate::apply::ApplyError;
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{HistoryError, ProjectFiles};
use crate::library::tests::memory_store::MemoryStore;
use crate::rendering::RenderProblem;

#[test]
fn a_project_value_wins_over_the_template_default() {
    let plan = plan_go(&go_library(), &project_with_claude_md()).unwrap();

    assert!(text(&file(&plan, "CLAUDE.md").content).contains("Written in go."));
}

#[test]
fn without_a_project_value_the_default_is_used_and_nothing_is_recorded() {
    let no_values = values(&[]);
    let project = project_with_claude_md();

    let plan = plan_template(&go_library(), &project, ("go", &no_values)).unwrap();

    assert!(text(&file(&plan, "CLAUDE.md").content).contains("Written in rust."));
    assert!(plan.history().values.is_empty());
}

#[test]
fn a_variable_with_no_default_and_no_value_is_a_named_error() {
    let library = MemoryStore::default()
        .with_template(
            "t",
            "[[entry]]\nfragment = \"a.md\"\ntarget = \"A.md\"\nrender = true\n",
        )
        .with_fragment_bytes("a.md", b"# A\n\n{{ owner }}\n");
    let no_values = values(&[]);

    let refused = plan_template(&library, &MemoryProject::default(), ("t", &no_values));

    let Err(ApplyError::Render(errors)) = refused else {
        panic!("expected a render error, got {refused:?}");
    };
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].fragment, "a.md");
    assert!(matches!(
        &errors[0].problem,
        RenderProblem::Template { line: Some(3), .. }
    ));
}

#[test]
fn a_project_value_name_a_fragment_could_not_reach_is_refused() {
    let bad = values(&[("not-a-name", "x")]);

    let refused = plan_template(&go_library(), &project_with_claude_md(), ("go", &bad));

    let Err(ApplyError::History(HistoryError::InvalidValue { name, .. })) = refused else {
        panic!("expected an invalid value, got {refused:?}");
    };
    assert_eq!(name, "not-a-name");
}

#[test]
fn values_a_lock_without_templates_kept_are_used_under_the_request() {
    let mut project = project_with_claude_md();
    let lock = "version = 1\n\n[values]\nlang = \"zig\"\nteam = \"core\"\n";
    let plan = crate::history::WritePlan::new(vec![crate::history::FileChange::write(
        crate::history::LOCK_PATH,
        lock.as_bytes().to_vec(),
        false,
    )])
    .unwrap();
    project.write_all(&plan).unwrap();

    let planned = plan_go(&go_library(), &project).unwrap();

    let expected = values(&[("lang", "go"), ("team", "core")]);
    assert_eq!(planned.history().values, expected);
}
