use super::{merged, overridden};

#[test]
fn new_keys_follow_the_existing_ones_with_the_files_indentation_and_key_order() {
    let existing = "{\n    \"z\": 1,\n    \"a\": {\n        \"m\": 1\n    }\n}\n";
    let fragment = "{\n  \"a\": {\n    \"n\": {\n      \"deep\": [\n        1\n      ]\n    }\n  },\n  \"c\": 2,\n  \"b\": 3\n}\n";

    let result = merged(existing, fragment);

    let expected = "{\n    \"z\": 1,\n    \"a\": {\n        \"m\": 1,\n        \"n\": {\n            \"deep\": [\n                1\n            ]\n        }\n    },\n    \"c\": 2,\n    \"b\": 3\n}\n";
    assert_eq!(result, expected);
}

#[test]
fn a_crlf_file_gets_crlf_on_its_new_lines() {
    let existing = "{\r\n\t\"a\": 1\r\n}";
    let fragment = "{\n  \"b\": {\n    \"c\": 2\n  }\n}\n";

    let result = merged(existing, fragment);

    assert_eq!(
        result,
        "{\r\n\t\"a\": 1,\r\n\t\"b\": {\r\n\t\t\"c\": 2\r\n\t}\r\n}"
    );
}

#[test]
fn an_empty_container_in_a_spread_file_spreads_its_new_entries() {
    let existing = "{\n  \"hooks\": {},\n  \"allow\": []\n}";
    let fragment = "{\"hooks\": {\"Stop\": 1}, \"allow\": [\"x\", \"y\"]}";

    let result = merged(existing, fragment);

    let expected =
        "{\n  \"hooks\": {\n    \"Stop\": 1\n  },\n  \"allow\": [\n    \"x\",\n    \"y\"\n  ]\n}";
    assert_eq!(result, expected);
}

#[test]
fn a_file_on_one_line_stays_on_one_line() {
    let existing = "{\"a\":{},\"b\":[1]}\n";
    let fragment = "{\n  \"a\": {\n    \"x\": [\n      1\n    ]\n  },\n  \"b\": [2],\n  \"c\": {\n    \"d\": true\n  }\n}";

    let result = merged(existing, fragment);

    assert_eq!(
        result,
        "{\"a\":{\"x\":[1]},\"b\":[1,2],\"c\":{\"d\":true}}\n"
    );
}

#[test]
fn an_empty_file_object_takes_the_fragments_spread_layout() {
    let result = merged("{}\n", "{\n    \"a\": 1,\n    \"b\": 2\n}\n");

    assert_eq!(result, "{\n    \"a\": 1,\n    \"b\": 2\n}\n");
}

#[test]
fn an_overriding_value_on_several_lines_takes_the_files_indentation() {
    let existing = "{\n    \"a\": {\n        \"b\": 1\n    }\n}";
    let fragment = "{\n  \"a\": {\n    \"b\": [\n      1,\n      2\n    ]\n  }\n}";

    let result = overridden(existing, fragment);

    let expected =
        "{\n    \"a\": {\n        \"b\": [\n            1,\n            2\n        ]\n    }\n}";
    assert_eq!(result, expected);
}
