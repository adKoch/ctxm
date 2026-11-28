//! The core's `Version::parse` against the shared list of strings (`tests/shared/version-grammar.json`),
//! which the web test runs the contract's `Version` pattern over: the same verdicts on both sides.

use std::path::PathBuf;

use ctxm_core::library::Version;
use serde_json::Value;

/// catches: the core's version grammar drifting from the contract's pattern (and so from the stub,
/// which runs the pattern): a string one judges valid and the other refuses.
#[test]
fn the_core_judges_the_shared_version_strings_as_the_list_says() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/shared/version-grammar.json");
    let list: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for case in list["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let valid = case["valid"].as_bool().unwrap();
        assert_eq!(Version::parse(text).is_ok(), valid, "{text:?}");
    }
}
