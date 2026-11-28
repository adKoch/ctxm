use clap::Parser;

use super::*;
use crate::cli::Cli;

fn refusal_of(arguments: &[&str]) -> String {
    let Err(error) = Cli::try_parse_from(arguments) else {
        panic!("the line is refused");
    };
    one_line(&error)
}

// catches: a stray argument or a bad value that reaches stderr with a raw escape, a bidi mark, a
// line break or its whole length, as clap's own print would.
#[test]
fn a_hostile_argument_gives_one_escaped_and_cut_line() {
    let hostile = format!("--x\u{1b}[31m\u{202e}\nforged{}", "a".repeat(100_000));
    let line = refusal_of(&["ctxm", &hostile]);
    assert!(!line.contains(['\u{1b}', '\u{202e}', '\n']), "{line}");
    assert!(line.len() < 400, "{}", line.len());
    assert!(line.starts_with("error: "), "{line}");
}

#[test]
fn a_bad_value_gives_one_escaped_line() {
    let line = refusal_of(&["ctxm", "apply", "--commit"]);
    assert!(!line.contains('\n'), "{line}");
}
