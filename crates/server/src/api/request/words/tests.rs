use super::unknown_parameter;

fn said_for(name: &str) -> String {
    unknown_parameter(name).message
}

fn unknown(shown: &str) -> String {
    format!("unknown query parameter \"{shown}\"")
}

/// catches: a parameter name cut by its length in bytes or characters before escaping, so a
/// name of escapes prints far more than the line promises, or an escape cut in half.
#[test]
fn a_name_is_cut_by_what_it_prints_and_an_escape_is_kept_whole() {
    assert_eq!(said_for("evil"), unknown("evil"));
    assert_eq!(
        said_for(&"x".repeat(41)),
        unknown(&format!("{}...", "x".repeat(40)))
    );
    let hidden = format!("{}\u{202e}", "x".repeat(33));
    assert_eq!(
        said_for(&hidden),
        unknown(&format!("{}...", "x".repeat(33)))
    );
    let fits = format!("{}\u{202e}", "x".repeat(32));
    assert_eq!(
        said_for(&fits),
        unknown(&format!("{}\\u{{202e}}", "x".repeat(32)))
    );
    let cut_after = format!("{}\u{202e}cd", "x".repeat(32));
    assert_eq!(
        said_for(&cut_after),
        unknown(&format!("{}\\u{{202e}}...", "x".repeat(32)))
    );
}
