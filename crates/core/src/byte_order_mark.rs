//! The UTF-8 byte-order mark: an encoding marker at the start of a file, not content (ADR-014).

const MARK: &str = "\u{feff}";

/// The leading mark (empty when there is none) and the rest of the bytes.
pub(crate) fn split_bytes(bytes: &[u8]) -> (&[u8], &[u8]) {
    bytes.split_at(leading_length(bytes.starts_with(MARK.as_bytes())))
}

/// The leading mark (empty when there is none) and the rest of the text.
pub(crate) fn split_str(text: &str) -> (&str, &str) {
    text.split_at(leading_length(text.starts_with(MARK)))
}

fn leading_length(has_mark: bool) -> usize {
    if has_mark {
        MARK.len()
    } else {
        0
    }
}
