//! TSK-165: the lock keeps a project's templates in the order they were added, the order the
//! whole is flattened in (REQ-009 §2.1, ADR-022 §1); files and folders stay sorted.

use super::lock::EXPECTED_LOCK;
use super::{applied_history, template};
use crate::history::{parse_lock, render_lock, History, HistoryError};

/// `applied_history` with its templates `[b, a]`, out of name order, and a file of each.
fn history_of_b_then_a() -> History {
    let mut history = applied_history();
    history.templates = vec![template("b"), template("a")];
    history.files[0].templates = vec!["b".to_string()];
    history.files[1].templates = vec!["a".to_string()];
    history
}

fn template_names(history: &History) -> Vec<&str> {
    history.templates.iter().map(|t| t.name.as_str()).collect()
}

#[test]
fn templates_read_back_in_the_order_they_were_added() {
    let history = history_of_b_then_a();

    let read = parse_lock(&render_lock(&history).unwrap()).unwrap();

    assert_eq!(template_names(&read), ["b", "a"]);
    assert_eq!(read, history);
}

#[test]
fn a_lock_of_one_template_saves_unchanged_from_formats_4_to_6() {
    let format_4 = EXPECTED_LOCK
        .replace("version = 6", "version = 4")
        .replace("templates = [\"go\"]", "template = \"go\"");
    let format_5 = EXPECTED_LOCK.replace("version = 6", "version = 5");

    for text in [EXPECTED_LOCK.to_string(), format_4, format_5] {
        let saved = render_lock(&parse_lock(&text).unwrap()).unwrap();

        assert_eq!(saved, EXPECTED_LOCK);
    }
}

#[test]
fn a_lock_listing_a_template_twice_is_refused_naming_it() {
    let text = render_lock(&history_of_b_then_a()).unwrap();
    let repeated = text.replacen("name = \"a\"", "name = \"b\"", 1);

    let error = parse_lock(&repeated).unwrap_err();

    let expected = HistoryError::Duplicate {
        kind: "template",
        name: "b".to_string(),
    };
    assert_eq!(error, expected);
    assert!(error.to_string().contains('b'), "{error}");
}
