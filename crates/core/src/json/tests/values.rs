//! What the parser accepts and which values count as the same.

use super::super::parse::parse;

fn parses(text: &str) -> bool {
    parse(text).is_some()
}

fn same(one: &str, two: &str) -> bool {
    parse(one).unwrap().same_value(&parse(two).unwrap())
}

#[test]
fn valid_json_of_every_kind_parses() {
    let text = " {\"a\": [true, false, null, -0.5e+3, 0, \"\\\"\\\\\\/\\b\\f\\n\\r\\t\\u00e9\\ud83d\\ude00\"], \"b\": {}}\t\r\n";

    assert!(parses(text));
    assert!(parses("\"\\ud800 lone surrogate\""));
    assert!(parses("[]"));
}

#[test]
fn json_that_breaks_the_grammar_is_refused() {
    let invalid = [
        "",
        "{",
        "[1,]",
        "{\"a\":1,}",
        "01",
        "1.",
        ".5",
        "-",
        "1e",
        "+1",
        "tru",
        "nul",
        "{a: 1}",
        "'a'",
        "\"tab\there\"",
        "\"\\x\"",
        "\"\\u12g4\"",
        "\"open",
        "1 2",
        "{\"a\" 1}",
        "// comment\n{}",
        "NaN",
        "\u{feff}{}",
    ];
    for text in invalid {
        assert!(!parses(text), "{text:?}");
    }
}

#[test]
fn a_key_twice_in_one_object_is_invalid() {
    assert!(!parses("{\"a\": 1, \"a\": 2}"));
    assert!(!parses("{\"a\": 1, \"\\u0061\": 1}"));
    assert!(parses("{\"a\": {\"a\": 1}}"));
}

#[test]
fn nesting_deeper_than_the_limit_is_invalid_instead_of_overflowing() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));

    assert!(!parses(&deep));
    assert!(parses(&format!("{}{}", "[".repeat(100), "]".repeat(100))));
}

#[test]
fn numbers_are_equal_by_value_not_spelling() {
    assert!(same("1", "1.0"));
    assert!(same("150", "1.5e2"));
    assert!(same("0", "-0.0e7"));
    assert!(!same("12345678901234567890", "12345678901234567891"));
    assert!(!same("1", "-1"));
    assert!(!same("1", "\"1\""));
}

#[test]
fn objects_are_equal_whatever_their_key_order() {
    assert!(same("{\"a\": 1, \"b\": [2]}", "{\"b\": [2], \"a\": 1}"));
    assert!(!same("{\"a\": 1}", "{\"a\": 1, \"b\": 2}"));
    assert!(!same("[1, 2]", "[2, 1]"));
}
