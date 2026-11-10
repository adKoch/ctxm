use super::{combined, merged, overridden, text};
use crate::merge_type::MergeType;

/// REQ-005 §1.1: the settings file a template adds to.
#[test]
fn a_settings_fragment_adds_its_missing_permission_and_hook_and_keeps_the_model() {
    let existing = "{\n  \"model\": \"opus\",\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\"\n    ]\n  }\n}\n";
    let fragment = "{\n  \"permissions\": {\n    \"allow\": [\"Bash(ls)\", \"Bash(git status)\"]\n  },\n  \"hooks\": {\"Stop\": []}\n}\n";

    let result = merged(existing, fragment);

    let expected = "{\n  \"model\": \"opus\",\n  \"permissions\": {\n    \"allow\": [\n      \"Bash(ls)\",\n      \"Bash(git status)\"\n    ]\n  },\n  \"hooks\": {\"Stop\": []}\n}\n";
    assert_eq!(result, expected);
}

#[test]
fn no_merge_type_merges_like_json_merge() {
    let (existing, fragment) = ("{\"a\": 1}", "{\"a\": 2, \"b\": 3}");

    let result = text(combined(None, existing, fragment));

    assert_eq!(result, "{\"a\": 1, \"b\": 3}");
}

#[test]
fn json_merge_keeps_the_files_value_on_a_clash() {
    let result = merged("{\"model\": \"opus\"}", "{\"model\": \"sonnet\"}");

    assert_eq!(result, "{\"model\": \"opus\"}");
}

#[test]
fn json_override_writes_the_fragments_value_on_a_clash() {
    let result = overridden("{\"model\": \"opus\", \"x\": 1}", "{\"model\": \"sonnet\"}");

    assert_eq!(result, "{\"model\": \"sonnet\", \"x\": 1}");
}

#[test]
fn an_array_takes_the_fragments_missing_entries_once_in_both_merge_types() {
    let (existing, fragment) = ("[1, 2]", "[2, 3, 3, 4]");

    assert_eq!(merged(existing, fragment), "[1, 2, 3, 4]");
    assert_eq!(overridden(existing, fragment), "[1, 2, 3, 4]");
}

#[test]
fn array_entries_compare_as_json_values_not_as_text() {
    let existing = "[{\"a\": 1, \"b\": [1.0]}, \"\\u0041\"]";
    let fragment = "[{\"b\": [10e-1], \"a\": 1}, \"A\"]";

    assert_eq!(merged(existing, fragment), existing);
}

/// TSK-105 review: exponents beyond 64 bits once compared equal, so the union dropped an entry.
#[test]
fn an_array_keeps_entries_whose_huge_exponents_differ() {
    let existing = "[1e99999999999999999999]";

    let result = merged(
        existing,
        "[1e99999999999999999998, 10e99999999999999999998]",
    );

    assert_eq!(result, "[1e99999999999999999999, 1e99999999999999999998]");
}

#[test]
fn objects_merge_by_key_all_the_way_down() {
    let existing = "{\"a\": {\"b\": {\"c\": 1}}}";
    let fragment = "{\"a\": {\"b\": {\"d\": 2}, \"e\": 3}}";

    let result = merged(existing, fragment);

    assert_eq!(result, "{\"a\": {\"b\": {\"c\": 1, \"d\": 2}, \"e\": 3}}");
}

#[test]
fn override_replaces_a_value_of_another_kind_as_a_whole() {
    let result = overridden(
        "{\"a\": [1], \"b\": {\"c\": 1}}",
        "{\"a\": {\"x\": 1}, \"b\": 2}",
    );

    assert_eq!(result, "{\"a\": {\"x\": 1}, \"b\": 2}");
}

#[test]
fn a_fragment_that_adds_nothing_returns_the_file_byte_for_byte() {
    let existing = "\u{feff}{ \"a\" :1,\r\n\t\"b\": [ 1 ] }\r\n";

    assert_eq!(overridden(existing, "{\"a\": 1.0, \"b\": [1]}"), existing);
    assert_eq!(merged(existing, " \n"), existing);
}

#[test]
fn an_empty_file_takes_the_fragment_in_the_files_line_ending() {
    let result = merged("\u{feff}\r\n", "\u{feff}{\n  \"a\": 1\n}\n");

    assert_eq!(result, "\u{feff}{\r\n  \"a\": 1\r\n}\r\n");
}

#[test]
fn replace_and_skip_if_exists_work_as_for_other_types() {
    let replaced = combined(Some(MergeType::Replace), "{\"a\": 1}", "{\"b\": 2}");
    let skipped = combined(Some(MergeType::SkipIfExists), "{\"a\": 1}", "{\"b\": 2}");

    assert_eq!(replaced.content, b"{\"b\": 2}");
    assert_eq!(skipped.content, b"{\"a\": 1}");
}
