//! The `template.toml` format: what is read, what is reserved, what is refused.

use std::collections::BTreeMap;

use crate::library::{FragmentItem, Item, LibraryError, Manifest, VariableProblem};

// Changing the description in place: `format/description.rs`.
mod description;

const FULL: &str = r#"
[template]
description = "A forked template"
forked-from = ["base@0123abc", "extra@4567def"]

[variables]
language = "rust"

[[entry]]
link = "base"

[[entry]]
fragment = "a.md"
target = "docs/a.md"
merge-type = "append"
render = true
"#;

#[test]
fn a_full_template_toml_is_read() {
    let manifest = Manifest::parse("forked", FULL).unwrap();

    assert_eq!(manifest.description.as_deref(), Some("A forked template"));
    assert_eq!(manifest.forked_from, ["base@0123abc", "extra@4567def"]);
    assert_eq!(
        manifest.variables,
        BTreeMap::from([("language".into(), "rust".into())])
    );
    assert_eq!(manifest.items[0], Item::Link("base".into()));
    assert_eq!(
        manifest.items[1],
        Item::Fragment(FragmentItem {
            fragment: "a.md".into(),
            target: "docs/a.md".into(),
            merge_type: Some("append".into()),
            render: true,
        })
    );
}

#[test]
fn an_empty_template_toml_is_an_empty_template() {
    let manifest = Manifest::parse("empty", "").unwrap();

    assert!(manifest.items.is_empty());
}

#[test]
fn an_unknown_key_is_refused_so_typos_do_not_pass() {
    let error = Manifest::parse("typo", "[[entry]]\nfragmnt = \"a.md\"\n").unwrap_err();

    assert!(matches!(error, LibraryError::Unreadable { ref template, .. } if template == "typo"));
}

#[test]
fn a_parse_error_is_shown_without_live_terminal_escapes() {
    let error = Manifest::parse("bad", "[[entry \u{1b}[31mRED\n").unwrap_err();

    let message = error.to_string();
    assert!(!message.contains('\u{1b}'));
    assert!(message.contains("\\u{1b}"));
    assert!(
        message.lines().count() > 1,
        "the parse error keeps its lines"
    );
}

#[test]
fn invalid_toml_is_refused_with_the_template_named() {
    let error = Manifest::parse("bad", "[[entry\n").unwrap_err();

    assert!(error
        .to_string()
        .starts_with("template `bad`: template.toml is invalid"));
}

#[test]
fn variable_names_that_are_not_identifiers_or_are_reserved_are_refused_by_name() {
    for name in ["test-command", "1st", "a b", "", "project", "naïve"] {
        let text = format!("[variables]\n\"{name}\" = \"x\"\n");

        let error = Manifest::parse("vars", &text).unwrap_err();

        let LibraryError::InvalidVariable { name: refused, .. } = &error else {
            panic!("`{name}` was not refused: {error:?}");
        };
        assert_eq!(refused, name);
        assert!(error.to_string().starts_with("template `vars`: variable"));
    }
}

#[test]
fn names_jinja_reads_as_literals_are_refused_like_project() {
    for name in ["true", "false", "none", "True", "False", "None", "not"] {
        let text = format!("[variables]\n{name} = \"x\"\n");

        let error = Manifest::parse("vars", &text).unwrap_err();

        let LibraryError::InvalidVariable {
            name: refused,
            problem,
            ..
        } = &error
        else {
            panic!("`{name}` was not refused: {error:?}");
        };
        assert_eq!(refused, name);
        assert_eq!(*problem, VariableProblem::Reserved);
    }
}

#[test]
fn identifier_variable_names_are_accepted() {
    let manifest = Manifest::parse("vars", "[variables]\n_a1 = \"x\"\nTestCommand = \"y\"\n");

    assert_eq!(manifest.unwrap().variables.len(), 2);
}
