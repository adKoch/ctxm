//! Golden vector harness: runs every case in `tests/vectors/<format>/<case>/` (layout and rules:
//! `tests/vectors/README.md`). Part of `scripts/test.sh`.

mod byte_diff;
mod case;
mod operations;
mod runner;
mod self_check;

use std::path::PathBuf;

#[test]
fn every_golden_vector_matches_its_expected_output() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/vectors");
    let failures = runner::run_all(&root);
    assert!(failures.is_empty(), "{}", describe(&failures));
}

fn describe(failures: &[runner::Failure]) -> String {
    let lines: Vec<String> = failures
        .iter()
        .map(|failure| format!("  {}: {}", failure.case_name, failure.reason))
        .collect();
    format!(
        "{} golden vector(s) failed:\n{}",
        failures.len(),
        lines.join("\n")
    )
}
