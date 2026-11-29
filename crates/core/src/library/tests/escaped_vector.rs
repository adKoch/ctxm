//! The core's `escaped` against the shared vector of hostile text (`tests/shared/escaped-vector.tsv`),
//! which the web test runs the stub's `shownOf` over: the same printed text on both sides.

use std::path::PathBuf;

use crate::library::escaped;

/// catches: the core's `escaped` printing a hostile character (NUL, a combining mark, an unassigned
/// code point, an RLO) otherwise than the vector says, so the stub's `shownOf`, which follows the
/// vector, answers other than the server.
#[test]
fn escaped_prints_the_shared_vector_as_the_file_says() {
    for line in cases() {
        let (code_points, printed) = line.split_once('\t').unwrap();
        assert_eq!(escaped(&text_of(code_points)), printed, "{code_points}");
    }
}

fn cases() -> Vec<String> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/shared/escaped-vector.tsv");
    let file = std::fs::read_to_string(path).unwrap();
    let lines = file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty());
    lines.map(str::to_owned).collect()
}

fn text_of(code_points: &str) -> String {
    let hex = code_points.split(' ');
    hex.map(|code| char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap())
        .collect()
}
