//! Describes how two outputs differ: readable text for UTF-8, the first differing byte for binary.

use crate::case::Outcome;

const CONTEXT_BYTES: usize = 8;

pub fn describe_difference(expected: &Outcome, actual: &Outcome) -> String {
    match (
        std::str::from_utf8(expected.bytes()),
        std::str::from_utf8(actual.bytes()),
    ) {
        (Ok(expected_text), Ok(actual_text)) => format!(
            "expected {}({expected_text:?})\n     actual {}({actual_text:?})",
            variant_name(expected),
            variant_name(actual)
        ),
        _ => describe_bytes(expected, actual),
    }
}

fn describe_bytes(expected: &Outcome, actual: &Outcome) -> String {
    let (expected_bytes, actual_bytes) = (expected.bytes(), actual.bytes());
    let kind = describe_kind_difference(expected, actual);
    let offset = first_difference(expected_bytes, actual_bytes);
    let position = if expected_bytes == actual_bytes {
        "the bytes are identical".to_string()
    } else {
        format!("binary output differs at byte {offset}")
    };
    format!(
        "{kind}{position} (expected {} bytes, actual {} bytes)\n     \
         expected near it: {}\n     actual near it:   {}",
        expected_bytes.len(),
        actual_bytes.len(),
        hex_window(expected_bytes, offset),
        hex_window(actual_bytes, offset),
    )
}

fn describe_kind_difference(expected: &Outcome, actual: &Outcome) -> String {
    if std::mem::discriminant(expected) == std::mem::discriminant(actual) {
        return String::new();
    }
    format!(
        "expected {} but got {}; ",
        kind_name(expected),
        kind_name(actual)
    )
}

fn variant_name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Merged(_) => "Merged",
        Outcome::Conflicted(_) => "Conflicted",
    }
}

fn kind_name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Merged(_) => "a clean merge",
        Outcome::Conflicted(_) => "a conflict",
    }
}

fn first_difference(expected: &[u8], actual: &[u8]) -> usize {
    expected
        .iter()
        .zip(actual)
        .position(|(left, right)| left != right)
        .unwrap_or(expected.len().min(actual.len()))
}

fn hex_window(bytes: &[u8], offset: usize) -> String {
    let start = offset.saturating_sub(CONTEXT_BYTES / 2);
    let end = (start + CONTEXT_BYTES).min(bytes.len());
    let hex: Vec<String> = bytes[start.min(end)..end]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("[{start}..{end}] {}", hex.join(" "))
}
