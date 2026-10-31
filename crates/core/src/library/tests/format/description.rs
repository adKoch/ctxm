//! `Manifest::replace_description`: the new text reads back exactly, everything else stays.

use crate::library::{LibraryError, Manifest};

const KEPT: &str = r#"# The workflow every Rust project starts from.
[template] # header comment
description = "Old one"   # trailing comment
forked-from = ["base@0123abc"]

[variables]
language = 'rust'   # literal string kept as written

[[entry]]
link = "base"

[[entry]]
fragment = "a.md"
target   = "docs/a.md"
render = true
"#;

fn replaced(text: &str, description: &str) -> String {
    Manifest::replace_description("t", text, description).unwrap()
}

fn description_of(text: &str) -> Option<String> {
    Manifest::parse("t", text).unwrap().description
}

#[test]
fn a_multi_line_description_replaces_only_the_old_value() {
    let edited = replaced(KEPT, "# Rust\n\n- one\n- two\n");

    let expected = KEPT.replace("\"Old one\"", "\"\"\"\n# Rust\n\n- one\n- two\n\"\"\"");
    assert_eq!(edited, expected);
    assert_eq!(description_of(&edited).unwrap(), "# Rust\n\n- one\n- two\n");
}

#[test]
fn a_one_line_description_stays_a_one_line_string() {
    let edited = replaced(KEPT, "New one");

    assert_eq!(edited, KEPT.replace("Old one", "New one"));
}

#[test]
fn hostile_text_reads_back_exactly_and_shows_no_hidden_character() {
    let hostile = [
        "\"\"\"",
        "ends in a quote\"",
        "\"\"\n\"\"\"\n\"",
        "back\\slash\\",
        "\\\nline",
        "''' literal",
        "crlf\r\nline",
        "lone\rcr",
        "nul\u{0}",
        "esc\u{1b}[31m\nred",
        "del\u{7f}",
        "tab\tkept\n",
        "rlo\u{202E}cod.exe\n",
        "tag\u{E0041}",
        "zero\u{200B}width",
        "\nleading newline",
        "",
    ];
    for text in hostile {
        let edited = replaced(KEPT, text);

        assert_eq!(description_of(&edited).as_deref(), Some(text), "{text:?}");
        let hidden = |c: char| c.is_control() && !matches!(c, '\n' | '\t');
        let invisible = ['\u{202E}', '\u{E0041}', '\u{200B}'];
        assert!(
            !edited.chars().any(|c| hidden(c) || invisible.contains(&c)),
            "{edited:?}"
        );
    }
}

#[test]
fn a_template_table_without_description_gets_it_after_its_header_line() {
    let text = "[template] # kept\nforked-from = []\n\n[[entry]]\nlink = \"base\"\n";

    let edited = replaced(text, "a\nb");

    let expected = "[template] # kept\ndescription = \"\"\"\na\nb\"\"\"\nforked-from = []\n\n[[entry]]\nlink = \"base\"\n";
    assert_eq!(edited, expected);
}

#[test]
fn a_file_without_template_table_gets_one_at_the_end() {
    let text = "variables = { a = \"b\" }\n[[entry]]\nlink = \"base\"";

    let edited = replaced(text, "New");

    assert_eq!(
        edited,
        format!("{text}\n\n[template]\ndescription = \"New\"\n")
    );
    assert_eq!(description_of(&edited).unwrap(), "New");
    assert_eq!(description_of(&replaced("", "x")).unwrap(), "x");
}

#[test]
fn new_lines_follow_the_crlf_of_the_file() {
    let text = "[template]\r\nforked-from = []\r\n";

    let edited = replaced(text, "a\nb");

    assert_eq!(
        edited,
        "[template]\r\ndescription = \"\"\"\na\nb\"\"\"\r\nforked-from = []\r\n"
    );
}

#[test]
fn an_inline_description_is_replaced_in_place() {
    let text = "template = { description = \"old\", forked-from = [] }\n";

    let edited = replaced(text, "x\ny");

    assert_eq!(description_of(&edited).unwrap(), "x\ny");
    assert!(edited.ends_with(", forked-from = [] }\n"));
}

#[test]
fn an_inline_or_dotted_template_without_description_is_refused_with_a_reason() {
    for text in [
        "template = { forked-from = [] }\n",
        "template.forked-from = []\n",
    ] {
        let error = Manifest::replace_description("t", text, "x").unwrap_err();

        assert!(matches!(error, LibraryError::Unreadable { .. }), "{text}");
        let message = error.to_string();
        assert!(
            message.contains("give `[template]` a header line"),
            "{message}"
        );
    }
}

#[test]
fn an_invalid_template_toml_is_refused_as_unreadable() {
    let error = Manifest::replace_description("t", "[[entry]]\nfragmnt = 1\n", "x").unwrap_err();

    assert!(matches!(error, LibraryError::Unreadable { ref template, .. } if template == "t"));
}
