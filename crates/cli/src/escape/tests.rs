use super::*;

#[test]
fn plain_text_stays_as_it_is() {
    assert_eq!(escaped("claude-base/ünï"), "claude-base/ünï");
}

#[test]
fn escape_sequences_and_line_breaks_are_written_out() {
    assert_eq!(escaped("a\u{1b}[31m\nb\tc"), "a\\u{1b}[31m\\nb\\tc");
}

#[test]
fn right_to_left_override_is_written_out() {
    assert_eq!(escaped("a\u{202e}b"), "a\\u{202e}b");
}

#[test]
fn quotes_and_backslashes_cannot_end_a_field_early() {
    assert_eq!(escaped("a\"b\\c"), "a\\\"b\\\\c");
}
