use super::*;

const INVALID_TOML: &str = "[a\nx = 1\n";
const VALID_TOML: &str = "[a]\nx = 1\n";

fn assert_unreadable(combined: &Combined, existing: &[u8], source: ContentSource) {
    assert_eq!(combined.content, existing);
    let expected = WarningKind::Unreadable {
        source,
        problem: ContentProblem::InvalidToml,
    };
    assert_eq!(combined.warnings.len(), 1);
    assert_eq!(combined.warnings[0].kind, expected);
    assert_eq!(combined.warnings[0].target, "config.toml");
}

fn combined_with(merge_type: MergeType, existing: &str, fragment: &str) -> Combined {
    let given = combination(Some(merge_type), existing, fragment);
    combine(&TomlHandler::new(), given).expect("combines")
}

#[test]
fn an_invalid_file_is_left_unchanged_and_reported_as_invalid_toml() {
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let combined = combined_with(merge_type, INVALID_TOML, "[a]\ny = 2\n");
        assert_unreadable(&combined, INVALID_TOML.as_bytes(), ContentSource::Existing);
    }
}

#[test]
fn an_invalid_fragment_is_left_out_and_reported_as_invalid_toml() {
    for merge_type in [MergeType::TomlMerge, MergeType::TomlOverride] {
        let combined = combined_with(merge_type, VALID_TOML, INVALID_TOML);
        assert_unreadable(&combined, VALID_TOML.as_bytes(), ContentSource::Fragment);
    }
}

#[test]
fn a_file_that_is_not_utf8_counts_as_invalid_toml() {
    let latin1 = b"a = \"caf\xe9\"\n";
    let given = Combination {
        existing: latin1,
        ..combination(TOML_MERGE, "", "b = 1\n")
    };
    let combined = TomlHandler::new().combine(&given).unwrap();
    assert_unreadable(&combined, latin1, ContentSource::Existing);
}

#[test]
fn the_report_says_invalid_toml_and_never_that_the_file_exists() {
    let combined = merged(INVALID_TOML, "[a]\ny = 2\n");
    let message = combined.warnings[0].to_string();
    assert!(message.contains("config.toml") && message.contains("invalid TOML"));
    assert!(!message.contains("already exists"));
}
