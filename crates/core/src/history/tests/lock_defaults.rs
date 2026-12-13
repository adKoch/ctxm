//! Lock format 7 (REQ-011 §3): `[defaults]`, the template defaults kept for the own layer's
//! rendered parts. A cloned lock is input from outside, so the table gets a variable's checks.

use std::collections::BTreeMap;

use super::{applied_history, as_older_format};
use crate::draft::OwnFragment;
use crate::history::{own_layer_defaults, parse_lock, render_lock, History, HistoryError};
use crate::library::VariableProblem;

fn with_default(name: &str) -> History {
    let mut history = applied_history();
    history
        .defaults
        .insert(name.to_string(), "godot".to_string());
    history
}

fn own_part(render: bool) -> OwnFragment {
    OwnFragment {
        target: "CLAUDE.md".to_string(),
        merge_type: None,
        render,
        content: b"{{ engine }}\n".to_vec(),
    }
}

/// catches: the kept defaults are lost between a save and the next read.
#[test]
fn kept_defaults_read_back() {
    let history = with_default("engine");
    let text = render_lock(&history).unwrap();

    let read = parse_lock(&text).unwrap();

    assert!(text.contains("[defaults]\nengine = \"godot\"\n"), "{text}");
    assert_eq!(read, history);
}

/// catches: a lock of an older format carrying the table is read as if its version had it.
#[test]
fn kept_defaults_are_refused_before_format_7() {
    let text = render_lock(&with_default("engine")).unwrap();

    let older = parse_lock(&as_older_format(&text, 6)).unwrap_err();
    assert!(matches!(
        &older,
        HistoryError::NeedsVersion {
            key: "defaults",
            version: 7
        }
    ));
}

/// catches: a hand-edited or cloned lock gives the renderer a default under a name no template
/// variable can have (the built-in `project`, a name that is no identifier).
#[test]
fn a_kept_default_under_a_name_no_variable_has_is_refused_on_save_and_read() {
    for (name, problem) in [
        ("project", VariableProblem::Reserved),
        ("my-engine", VariableProblem::NotIdentifier),
    ] {
        let text = render_lock(&with_default("engine")).unwrap();
        let hostile = text.replace("engine = ", &format!("{name:?} = "));

        let refused = HistoryError::InvalidDefault {
            name: name.to_string(),
            problem,
        };
        assert_eq!(render_lock(&with_default(name)).unwrap_err(), refused);
        assert_eq!(parse_lock(&hostile).unwrap_err(), refused);
    }
}

/// catches: defaults are kept for a project whose own layer renders nothing (every lock would
/// grow and a 0.7 project's first update would no longer be up to date), or dropped for one
/// that does.
#[test]
fn defaults_are_kept_only_for_an_own_layer_with_a_rendered_part() {
    let variables: BTreeMap<String, String> = [("engine".to_string(), "godot".to_string())].into();

    assert_eq!(own_layer_defaults(&[], &variables), BTreeMap::new());
    assert_eq!(
        own_layer_defaults(&[own_part(false)], &variables),
        BTreeMap::new()
    );
    assert_eq!(
        own_layer_defaults(&[own_part(false), own_part(true)], &variables),
        variables
    );
}
