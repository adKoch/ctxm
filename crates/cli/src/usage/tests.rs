use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use clap::Parser;

use super::*;
use crate::cli::Cli;

fn refusal_of(arguments: &[&str]) -> String {
    refusal_of_words(arguments.iter().map(OsString::from).collect())
}

fn refusal_of_words(arguments: Vec<OsString>) -> String {
    let Err(error) = Cli::try_parse_from(&arguments) else {
        panic!("the line is refused");
    };
    refusal(&error, &arguments).to_string()
}

// catches: a stray argument or a bad value that reaches stderr with a raw escape, a bidi mark, a
// line break or its whole length, as clap's own print would.
#[test]
fn a_hostile_argument_gives_one_escaped_and_cut_line() {
    let hostile = format!("--x\u{1b}[31m\u{202e}\nforged{}", "a".repeat(100_000));
    let line = refusal_of(&["ctxm", &hostile]);
    assert!(!line.contains(['\u{1b}', '\u{202e}', '\n']), "{line}");
    assert!(line.len() < 400, "{}", line.len());
    assert!(line.ends_with("...; see `ctxm --help`"), "{line}");
}

// catches: a refusal cut at clap's first line, so the argument a command is missing is not named.
#[test]
fn a_missing_argument_is_named_with_the_commands_own_help() {
    let line = refusal_of(&["ctxm", "template", "release", "coding"]);
    assert_eq!(
        line,
        "the following required arguments were not provided: <VERSION>; \
         see `ctxm template release --help`"
    );
}

// catches: the value of `-C` taken for a command, so the hint names a help the line was not for.
#[test]
fn the_value_of_an_option_is_not_read_as_a_command() {
    let line = refusal_of(&["ctxm", "-C", "draft", "apply", "--nope"]);
    assert!(line.ends_with("; see `ctxm apply --help`"), "{line}");
}

// catches: an option whose value is not UTF-8 (`-C<bytes>`) taken for the word clap refused, so
// the hint names `ctxm --help` for a line refused inside `apply`.
#[test]
fn an_option_whose_value_is_not_utf8_does_not_stop_the_hint() {
    let directory = OsString::from_vec(b"-C\xff".to_vec());
    let words = vec!["ctxm".into(), directory, "apply".into(), "--nope".into()];
    let line = refusal_of_words(words);
    assert!(line.ends_with("; see `ctxm apply --help`"), "{line}");
}

// catches: an unknown option walked past, so `ctxm --nope show x` points to `show`'s help though
// clap refused the line at the root, and `ctxm draft --nope show` to `draft show`'s.
#[test]
fn the_hint_stops_at_an_unknown_option() {
    let root = refusal_of(&["ctxm", "--nope", "show", "x"]);
    assert!(root.ends_with("; see `ctxm --help`"), "{root}");
    let draft = refusal_of(&["ctxm", "draft", "--nope", "show"]);
    assert!(draft.ends_with("; see `ctxm draft --help`"), "{draft}");
}

// catches: an unknown option whose name is not UTF-8 walked past as an option, so the hint names
// a command the line never reached.
#[test]
fn the_hint_stops_at_an_unknown_option_that_is_not_utf8() {
    let unknown = OsString::from_vec(b"--x\xff".to_vec());
    let line = refusal_of_words(vec!["ctxm".into(), unknown, "show".into(), "x".into()]);
    assert!(line.ends_with("; see `ctxm --help`"), "{line}");
}

// catches: a known option read as unknown (a global one after the command, or a value attached),
// so the hint stops before the command clap refused in.
#[test]
fn known_options_do_not_stop_the_hint() {
    let words = [
        "ctxm",
        "-Cdir",
        "template",
        "--porcelain",
        "-C",
        "x",
        "release",
        "coding",
    ];
    let line = refusal_of(&words);
    assert!(
        line.ends_with("; see `ctxm template release --help`"),
        "{line}"
    );
}

// catches: a mistyped command followed by a root command's name (`ctxm drfat show`) giving a hint
// to the help of a command the line never reached.
#[test]
fn the_hint_stops_at_the_word_clap_refused() {
    for line in [["ctxm", "drfat", "show"], ["ctxm", "tempalte", "status"]] {
        let refusal = refusal_of(&line);
        assert!(refusal.ends_with("; see `ctxm --help`"), "{refusal}");
    }
}

// catches: the cut counting the text before escaping, so 300 bidi marks print as about 2,400
// characters where the docs promise 300.
#[test]
fn three_hundred_bidi_marks_print_at_most_three_hundred_characters() {
    let refusal = refusal_of(&["ctxm", &"\u{202e}".repeat(300)]);
    let (statement, _hint) = refusal.split_once("; see `").expect("a hint");
    assert!(!statement.contains('\u{202e}'), "{statement}");
    assert!(statement.ends_with("..."), "{statement}");
    assert!(
        statement.chars().count() <= 303,
        "{}",
        statement.chars().count()
    );
}

// catches: `--help` or `--version` after a word the walk passes though clap refused it (a bare
// `-`, an option-like value of `-C`, a global option twice) read as unknown, so the hint stops at
// the flag and names another help than 0.8.0's.
#[test]
fn a_help_or_version_flag_after_a_passed_refusal_does_not_stop_the_hint() {
    let lines: [(&[&str], &str); 6] = [
        (&["ctxm", "-", "--help", "show", "x"], "ctxm show --help"),
        (&["ctxm", "-", "-V", "show", "x"], "ctxm show --help"),
        (
            &["ctxm", "draft", "-", "--help", "show"],
            "ctxm draft show --help",
        ),
        (
            &["ctxm", "-C", "--nope", "--help", "show", "x"],
            "ctxm show --help",
        ),
        (&["ctxm", "-", "-hCx", "show", "x"], "ctxm show --help"),
        (
            &["ctxm", "--porcelain", "--porcelain", "--help", "show", "x"],
            "ctxm show --help",
        ),
    ];
    for (line, help) in lines {
        let refusal = refusal_of(line);
        assert!(refusal.ends_with(&format!("; see `{help}`")), "{refusal}");
    }
}
