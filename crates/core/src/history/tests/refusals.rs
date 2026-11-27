//! What a lock may not say. One construct per case, so a failure names the construct.

use super::applied_history;
use crate::history::{parse_lock, render_lock, History, HistoryError, TemplatePin};
use crate::library::{PathProblem, VariableProblem};

fn with_value(name: &str) -> History {
    let mut history = applied_history();
    history.values.insert(name.to_string(), "x".to_string());
    history
}

fn with_file_path(path: &str) -> History {
    let mut history = applied_history();
    history.files[1].path = path.to_string();
    history
}

fn refused_value(name: &str) -> VariableProblem {
    let on_save = render_lock(&with_value(name)).unwrap_err();
    let on_read = parse_lock(&lock_text_with_value(name)).unwrap_err();
    assert_eq!(on_save, on_read);
    match on_save {
        HistoryError::InvalidValue { problem, .. } => problem,
        other => panic!("expected InvalidValue, got {other:?}"),
    }
}

fn lock_text_with_value(name: &str) -> String {
    let text = render_lock(&applied_history()).unwrap();
    text.replace("lang = \"go\"", &format!("lang = \"go\"\n{name:?} = \"x\""))
}

#[test]
fn a_value_name_that_is_not_an_identifier_is_refused_on_save_and_read() {
    assert_eq!(
        refused_value("test-command"),
        VariableProblem::NotIdentifier
    );
}

#[test]
fn a_value_name_starting_with_a_digit_is_refused() {
    assert_eq!(refused_value("1st"), VariableProblem::NotIdentifier);
}

#[test]
fn the_builtin_name_project_is_refused_as_a_value() {
    assert_eq!(refused_value("project"), VariableProblem::Reserved);
}

#[test]
fn the_literal_true_is_refused_as_a_value() {
    assert_eq!(refused_value("true"), VariableProblem::Reserved);
}

#[test]
fn the_value_error_names_the_value_and_the_rule() {
    let error = render_lock(&with_value("project")).unwrap_err();

    assert_eq!(
        error.to_string(),
        "project value `project` is refused: the name is reserved for a built-in"
    );
}

#[test]
fn a_file_path_that_leaves_the_project_is_refused() {
    let error = render_lock(&with_file_path("../outside")).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::UnsafePath {
            problem: PathProblem::LeavesProject,
            ..
        }
    ));
}

#[test]
fn an_absolute_file_path_is_refused() {
    let error = render_lock(&with_file_path("/etc/passwd")).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::UnsafePath {
            problem: PathProblem::Absolute,
            ..
        }
    ));
}

#[test]
fn a_managed_file_inside_the_history_folder_is_refused() {
    let error = render_lock(&with_file_path(".ctxm/ctxm.lock")).unwrap_err();

    assert_eq!(
        error,
        HistoryError::InsideHistoryFolder(".ctxm/ctxm.lock".into())
    );
}

#[test]
fn the_history_folder_is_refused_in_any_letter_case() {
    let error = render_lock(&with_file_path(".CTXM/base/x")).unwrap_err();

    assert!(matches!(error, HistoryError::InsideHistoryFolder(_)));
}

#[test]
fn a_file_listed_twice_is_refused() {
    let mut history = applied_history();
    history.files[1].path = history.files[0].path.clone();

    let error = render_lock(&history).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::Duplicate { kind: "file", .. }
    ));
}

#[test]
fn a_file_of_a_template_that_is_not_applied_is_refused() {
    let mut history = applied_history();
    history.files[1].templates = vec!["rust".to_string()];

    let error = render_lock(&history).unwrap_err();

    assert!(matches!(error, HistoryError::UnknownTemplate { .. }));
}

#[test]
fn an_unknown_merge_type_in_a_lock_is_refused() {
    let text = render_lock(&applied_history()).unwrap();

    let error = parse_lock(&text.replace("markdown-merge", "mystery")).unwrap_err();

    assert_eq!(error, HistoryError::UnknownMergeType("mystery".into()));
}

#[test]
fn a_commit_with_a_space_is_refused() {
    let mut history = applied_history();
    history.templates[0].pin = TemplatePin::Commit("abc def".to_string());

    let error = render_lock(&history).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::InvalidField {
            field: "commit",
            ..
        }
    ));
}

#[test]
fn a_template_listed_twice_is_refused() {
    let mut history = applied_history();
    history.templates.push(history.templates[0].clone());

    let error = render_lock(&history).unwrap_err();

    assert!(matches!(
        error,
        HistoryError::Duplicate {
            kind: "template",
            ..
        }
    ));
}
