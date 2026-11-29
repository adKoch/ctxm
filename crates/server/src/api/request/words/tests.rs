use super::escaped_within;

/// catches: a parameter name cut by its length in bytes or characters before escaping, so a
/// name of escapes prints far more than the line promises, or an escape cut in half.
#[test]
fn a_name_is_cut_by_what_it_prints_and_an_escape_is_kept_whole() {
    assert_eq!(escaped_within("evil", 40), "evil");
    assert_eq!(escaped_within("ab\u{202e}cd", 8), "ab...");
    assert_eq!(escaped_within("ab\u{202e}cd", 10), "ab\\u{202e}...");
    assert_eq!(
        escaped_within(&"x".repeat(41), 40),
        format!("{}...", "x".repeat(40))
    );
}
