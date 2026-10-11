//! Proves the harness itself: passing, failing and conflicting cases built in a temporary root.

use std::fs;

use tempfile::TempDir;

use crate::runner::{run_all, Failure};

/// A temporary vectors root that cases are added to, one file list per case.
struct VectorsRoot(TempDir);

impl VectorsRoot {
    fn new() -> Self {
        Self(TempDir::new().expect("temporary directory"))
    }

    fn with_case<Content: AsRef<[u8]>>(self, name: &str, files: &[(&str, Content)]) -> Self {
        let folder = self.0.path().join(name);
        fs::create_dir_all(&folder).expect("case folder");
        for (file, content) in files {
            fs::write(folder.join(file), content).expect("case file");
        }
        self
    }

    fn failures(&self) -> Vec<Failure> {
        run_all(self.0.path())
    }
}

fn append_case(expected: &str) -> Vec<(&str, &str)> {
    vec![
        ("operation", "operation: combine-text\nmerge-type: append\n"),
        ("existing", "a\n"),
        ("fragment", "b\n"),
        ("expected", expected),
    ]
}

const MERGE: &str = "operation: three-way-merge\n";

fn three_way_case<'a>(
    operation: &'a str,
    expectation: (&'a str, &'a str),
) -> Vec<(&'a str, &'a str)> {
    vec![
        ("operation", operation),
        ("base", "x\n"),
        ("ours", "y\n"),
        ("theirs", "z\n"),
        expectation,
    ]
}

const BINARY_EXISTING: &[u8] = &[0x89, b'P', b'N', b'G', 0x00, 0xff, 0x01];
const BINARY_FRAGMENT: &[u8] = &[0x89, b'P', b'N', b'G', 0x00, 0xfe, 0x02];

fn binary_case(expected: &[u8]) -> Vec<(&str, Vec<u8>)> {
    vec![
        ("operation", b"operation: combine-whole-file\n".to_vec()),
        ("existing", BINARY_EXISTING.to_vec()),
        ("fragment", BINARY_FRAGMENT.to_vec()),
        ("expected", expected.to_vec()),
    ]
}

#[test]
fn a_binary_case_passes_only_when_every_byte_matches() {
    let root = VectorsRoot::new().with_case("whole-file/same", &binary_case(BINARY_EXISTING));
    assert!(root.failures().is_empty());
}

#[test]
fn a_failing_binary_case_names_the_first_differing_byte_without_raw_binary() {
    let mut wrong = BINARY_EXISTING.to_vec();
    wrong[5] = 0x00;
    let root = VectorsRoot::new().with_case("whole-file/off-by-one", &binary_case(&wrong));
    let failures = root.failures();
    assert_eq!(failures[0].case_name, "whole-file/off-by-one");
    assert!(failures[0].reason.contains("differs at byte 5"));
    assert!(failures[0].reason.is_ascii());
}

#[test]
fn a_failing_text_case_shows_both_outputs_as_readable_text() {
    let root = VectorsRoot::new().with_case("text/readable", &append_case("a\nWRONG\r\n"));
    let reason = &root.failures()[0].reason;
    assert!(reason.contains(r#"Merged("a\nWRONG\r\n")"#));
    assert!(reason.contains(r#"Merged("a\nb\n")"#));
}

#[test]
fn identical_bytes_with_a_different_kind_are_reported_as_such() {
    let files = [
        ("operation", b"operation: combine-whole-file\n".to_vec()),
        ("existing", BINARY_EXISTING.to_vec()),
        ("fragment", BINARY_FRAGMENT.to_vec()),
        ("expected-conflict", BINARY_EXISTING.to_vec()),
    ];
    let root = VectorsRoot::new().with_case("whole-file/kind", &files);
    assert!(root.failures()[0]
        .reason
        .contains("the bytes are identical"));
}

#[test]
fn crlf_bytes_are_kept_and_compared_exactly() {
    let files = [
        (
            "operation",
            b"operation: combine-text\nmerge-type: append\n".as_slice(),
        ),
        ("existing", b"a\r\n"),
        ("fragment", b"b\r\n"),
        ("expected", b"a\r\nb\r\n"),
    ];
    let root = VectorsRoot::new().with_case("text/crlf", &files);
    assert!(root.failures().is_empty());
}

#[test]
fn a_case_with_the_expected_output_passes() {
    let root = VectorsRoot::new().with_case("text/append", &append_case("a\nb\n"));
    assert!(root.failures().is_empty());
}

#[test]
fn a_case_with_a_wrong_expected_output_fails_by_its_folder_name() {
    let root = VectorsRoot::new().with_case("text/append-wrong", &append_case("a\nWRONG\n"));
    let failures = root.failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].case_name, "text/append-wrong");
}

#[test]
fn a_case_expects_a_conflict_with_the_conflict_file() {
    let marked = "<<<<<<< ours\ny\n||||||| original\nx\n=======\nz\n>>>>>>> theirs\n";
    let files = three_way_case(MERGE, ("expected-conflict", marked));
    let root = VectorsRoot::new().with_case("text/conflict", &files);
    assert!(root.failures().is_empty());
}

#[test]
fn a_conflict_fails_a_case_that_expects_a_clean_merge() {
    let files = three_way_case(MERGE, ("expected", "y\n"));
    let root = VectorsRoot::new().with_case("text/surprise", &files);
    assert_eq!(root.failures().len(), 1);
}

#[test]
fn the_merge_type_of_a_case_reaches_the_operation() {
    let files = [
        (
            "operation",
            "operation: combine-text\nmerge-type: prepend\n",
        ),
        ("existing", "a\n"),
        ("fragment", "b\n"),
        ("expected", "b\na\n"),
    ];
    let root = VectorsRoot::new().with_case("text/prepend", &files);
    assert!(root.failures().is_empty());
}

#[test]
fn a_misspelt_setting_key_fails_instead_of_being_ignored() {
    let operation = "operation: three-way-merge\nmerge-typ: merge\n";
    let files = three_way_case(operation, ("expected", "z\n"));
    let failures = VectorsRoot::new().with_case("text/typo", &files).failures();
    assert!(failures[0].reason.contains("unknown key `merge-typ`"));
}

#[test]
fn a_case_without_an_expectation_fails_with_a_reason() {
    let files = [("operation", "operation: combine-text\nmerge-type: append\n")];
    let failures = VectorsRoot::new().with_case("text/bare", &files).failures();
    assert!(failures[0].reason.contains("missing `expected`"));
}

#[test]
fn an_unknown_operation_fails_with_its_name() {
    let files = [("operation", "operation: nothing\n"), ("expected", "")];
    let failures = VectorsRoot::new()
        .with_case("text/unknown", &files)
        .failures();
    assert!(failures[0].reason.contains("unknown operation `nothing`"));
}
