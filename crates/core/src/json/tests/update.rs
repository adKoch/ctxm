//! The 3-way update per key and per array entry (ADR-020 §5).

use super::JsonHandler;
use crate::handler::FormatHandler;
use crate::merge::MergeOutcome;

fn updated(base: &str, ours: &str, theirs: &str) -> MergeOutcome {
    JsonHandler::new().merge(base, ours, theirs)
}

fn clean(base: &str, ours: &str, theirs: &str) -> String {
    match updated(base, ours, theirs) {
        MergeOutcome::Clean(text) => text,
        conflicted => panic!("expected a clean merge, got {conflicted:?}"),
    }
}

/// REQ-005 §3: a local permission and a template's new hook both arrive.
#[test]
fn a_local_permission_and_a_new_template_hook_both_stay() {
    let base = "{\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\"]\n  }\n}\n";
    let ours = "{\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\", \"Bash(make)\"]\n  }\n}\n";
    let theirs = "{\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\"]\n  },\n  \"hooks\": {\"Stop\": []}\n}\n";

    let result = clean(base, ours, theirs);

    let expected = "{\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\", \"Bash(make)\"]\n  },\n  \"hooks\": {\"Stop\": []}\n}\n";
    assert_eq!(result, expected);
}

#[test]
fn an_entry_the_template_drops_goes_and_the_files_own_entries_stay() {
    let base = "{\"allow\": [\n  \"a\",\n  \"b\",\n  \"c\"\n]}";
    let ours = "{\"allow\": [\n  \"a\",\n  \"b\",\n  \"c\",\n  \"mine\"\n]}";
    let theirs = "{\"allow\": [\"a\", \"c\"]}";

    let result = clean(base, ours, theirs);

    assert_eq!(result, "{\"allow\": [\n  \"a\",\n  \"c\",\n  \"mine\"\n]}");
}

#[test]
fn entries_dropped_at_the_end_take_the_comma_before_them_and_new_ones_follow() {
    let (base, ours, theirs) = ("[1, 2, 3]", "[0, 1, 2, 3]", "[1, 4]");

    assert_eq!(clean(base, ours, theirs), "[0, 1, 4]");
}

#[test]
fn a_container_that_loses_every_entry_takes_the_new_ones() {
    assert_eq!(clean("[1, 2]", "[1, 2]", "[3]"), "[3]");
    assert_eq!(
        clean("{\"a\": [1]}", "{\"a\": [1], \"b\": 2}", "{\"a\": []}"),
        "{\"a\": [], \"b\": 2}"
    );
}

#[test]
fn a_key_changed_by_the_template_only_takes_the_new_value() {
    let base = "{\n    \"model\": \"opus\",\n    \"x\": 1\n}\n";
    let ours = "{\n    \"model\": \"opus\",\n    \"x\": 2\n}\n";
    let theirs = "{\"model\": \"sonnet\", \"x\": 1}";

    let result = clean(base, ours, theirs);

    assert_eq!(result, "{\n    \"model\": \"sonnet\",\n    \"x\": 2\n}\n");
}

#[test]
fn a_key_the_template_removes_goes_with_its_line() {
    let base = "{\n  \"a\": 1,\n  \"b\": 2,\n  \"c\": 3\n}\n";
    let ours = "{\n  \"a\": 1,\n  \"b\": 2,\n  \"c\": 3,\n  \"d\": 4\n}\n";

    assert_eq!(
        clean(base, ours, "{\"a\": 1, \"c\": 3}"),
        "{\n  \"a\": 1,\n  \"c\": 3,\n  \"d\": 4\n}\n"
    );
    assert_eq!(
        clean(base, base, "{\"a\": 1, \"b\": 2}"),
        "{\n  \"a\": 1,\n  \"b\": 2\n}\n"
    );
}

#[test]
fn the_same_change_on_both_sides_and_a_respelled_value_are_no_conflict() {
    let base = "{\"n\": 1, \"m\": \"a\"}";

    assert_eq!(
        clean(
            base,
            "{\"n\": 2, \"m\": \"a\"}",
            "{\"n\": 2.0, \"m\": \"a\"}"
        ),
        "{\"n\": 2, \"m\": \"a\"}"
    );
    assert_eq!(
        clean(
            base,
            "{\"n\": 3, \"m\": \"a\"}",
            "{\"m\":\"\\u0061\",\"n\":1}"
        ),
        "{\"n\": 3, \"m\": \"a\"}"
    );
}

#[test]
fn a_side_that_is_not_json_is_merged_by_lines() {
    let (base, ours, theirs) = ("{\n\"a\": 1\n}\n", "{\n\"a\": 1,\n}\n", "{\n\"a\": 2\n}\n");

    let result = updated(base, ours, theirs);

    assert_eq!(result, crate::merge::merge_lines(base, ours, theirs));
}

#[test]
fn the_files_byte_order_mark_stays_first_and_the_renders_is_dropped() {
    let result = clean(
        "\u{feff}{\"a\": 1}",
        "\u{feff}{\"a\": 1, \"b\": 2}",
        "\u{feff}{\"a\": 3}",
    );

    assert_eq!(result, "\u{feff}{\"a\": 3, \"b\": 2}");
}

#[test]
fn keys_the_template_removes_go_also_from_a_file_that_reordered_them() {
    let base = "{\n  \"c\": 3,\n  \"b\": 2,\n  \"a\": 1\n}\n";
    let ours = "{\n  \"a\": 1,\n  \"b\": 2,\n  \"c\": 3\n}\n";

    assert_eq!(clean(base, ours, "{\"a\": 1}"), "{\n  \"a\": 1\n}\n");
}
