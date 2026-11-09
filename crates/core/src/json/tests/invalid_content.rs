use super::{combined, combined_bytes, JsonHandler, JSON_MERGE, JSON_OVERRIDE, TARGET};
use crate::handler::{
    Combination, ContentProblem, ContentSource, FormatHandler, HandlerError, Warning, WarningKind,
};
use crate::merge_type::MergeType;

fn invalid(source: ContentSource) -> Vec<Warning> {
    vec![Warning {
        target: TARGET.to_string(),
        kind: WarningKind::Unreadable {
            source,
            problem: ContentProblem::InvalidJson,
        },
    }]
}

#[test]
fn an_invalid_existing_file_is_left_unchanged_with_a_warning_naming_it() {
    for merge_type in [None, JSON_MERGE, JSON_OVERRIDE] {
        let result = combined(merge_type, "{\"a\": 1,}\n", "{\"b\": 2}");

        assert_eq!(result.content, b"{\"a\": 1,}\n");
        assert_eq!(result.warnings, invalid(ContentSource::Existing));
    }
}

#[test]
fn an_invalid_fragment_leaves_the_file_unchanged_with_a_warning_naming_it() {
    let result = combined(JSON_MERGE, "{\"a\": 1}\n", "{\"b\": }");

    assert_eq!(result.content, b"{\"a\": 1}\n");
    assert_eq!(result.warnings, invalid(ContentSource::Fragment));
}

#[test]
fn the_warning_says_which_file_and_side_is_invalid() {
    let result = combined(JSON_MERGE, "{}", "not json");

    assert_eq!(
        result.warnings[0].to_string(),
        ".claude/settings.json: the fragment is invalid JSON, left unchanged"
    );
    assert_eq!(result.warnings[0].kind.name(), "fragment-invalid-json");
}

#[test]
fn content_that_is_not_utf8_is_invalid_json() {
    let result = combined_bytes(JSON_MERGE, b"{\"a\": \"\xff\"}", b"{}");

    assert_eq!(result.warnings, invalid(ContentSource::Existing));
}

#[test]
fn a_merge_type_of_another_format_is_refused() {
    let combination = Combination {
        target: ".mcp.json",
        existing: b"{}",
        fragment: b"{}",
        merge_type: Some(MergeType::TomlMerge),
    };
    let refused = JsonHandler.combine(&combination).unwrap_err();

    let expected = HandlerError::UnsupportedMergeType {
        target: ".mcp.json".to_string(),
        handler: "json",
        merge_type: MergeType::TomlMerge,
    };
    assert_eq!(refused, expected);
}
