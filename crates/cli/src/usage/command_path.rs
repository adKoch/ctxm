//! Which command a refused command line was for, so its refusal can name that command's own help
//! (`ctxm template release --help`). The words come from ctxm's own command tree, never from the
//! command line, so nothing typed reaches the hint.

use std::ffi::{OsStr, OsString};

use clap::{Arg, Command, CommandFactory};

use crate::cli::Cli;

/// The names of the commands `arguments` (the program's name first) reach, `ctxm` first. An
/// option's separate value is skipped, so `-C draft` is a directory, not the `draft` command; the
/// walk stops at the first word clap refused: an option its command does not take
/// (`ctxm --nope show` points to `ctxm --help`), or a word that names none of the subcommands its
/// command needs (`ctxm drfat show` points to `ctxm --help`, not to `show`'s).
pub fn of(arguments: &[OsString]) -> Vec<String> {
    let root = Cli::command();
    let mut command = root.clone();
    let mut path = vec![root.get_name().to_string()];
    let mut words = arguments.iter().skip(1);
    while let Some(word) = words.next() {
        match step_at(&root, &command, word) {
            Step::Stop => break,
            Step::SkipValue => {
                words.next();
            }
            Step::Pass => {}
            Step::Enter(subcommand) => {
                path.push(subcommand.get_name().to_string());
                command = *subcommand;
            }
        }
    }
    path
}

/// What the walk does at one word of the command line.
enum Step {
    /// The word is where clap refused the line (or `--`, after which nothing names a command).
    Stop,
    /// An option whose value is the next word.
    SkipValue,
    /// An option with its value attached or none, or a value of the command.
    Pass,
    /// The word names a subcommand.
    Enter(Box<Command>),
}

fn step_at(root: &Command, command: &Command, word: &OsStr) -> Step {
    let bytes = word.as_encoded_bytes();
    if bytes == b"--" {
        return Step::Stop;
    }
    if bytes.starts_with(b"-") {
        return option_step(&options_of(root, command), bytes);
    }
    match subcommand_named(command, word.to_str()) {
        Some(subcommand) => Step::Enter(Box::new(subcommand)),
        None if command.has_subcommands() => Step::Stop,
        None => Step::Pass,
    }
}

fn option_step(options: &[KnownOption], word: &[u8]) -> Step {
    if !is_known(options, word) {
        return Step::Stop;
    }
    match takes_separate_value(options, word) {
        true => Step::SkipValue,
        false => Step::Pass,
    }
}

/// An option a command takes: its long name, its letter, and whether a value goes with it.
struct KnownOption {
    long: Option<String>,
    short: Option<char>,
    takes_value: bool,
}

impl KnownOption {
    fn of(argument: &Arg) -> Self {
        KnownOption {
            long: argument.get_long().map(str::to_string),
            short: argument.get_short(),
            takes_value: argument.get_action().takes_values(),
        }
    }

    fn flag(long: &str, short: char) -> Self {
        KnownOption {
            long: Some(long.to_string()),
            short: Some(short),
            takes_value: false,
        }
    }
}

/// The options `command` takes: its own, the root's global ones, and the `--help` and
/// `--version` clap adds itself when it builds the command. Clap answers a line holding one as
/// help or version, so the walk meets one only after a word it passes though clap refused there:
/// a bare `-` (`ctxm - --help show x`), an option-like value of `-C` (`ctxm -C --nope --help
/// show x`) or a global option given twice (`ctxm --porcelain --porcelain --help show x`). There
/// it passes the flag and enters the next subcommand, as 0.8.0 does.
fn options_of(root: &Command, command: &Command) -> Vec<KnownOption> {
    let globals = root
        .get_arguments()
        .filter(|argument| argument.is_global_set());
    let declared = command.get_arguments().chain(globals);
    let mut options: Vec<KnownOption> = declared.map(KnownOption::of).collect();
    if !command.is_disable_help_flag_set() {
        options.push(KnownOption::flag("help", 'h'));
    }
    if command.get_version().is_some() && !command.is_disable_version_flag_set() {
        options.push(KnownOption::flag("version", 'V'));
    }
    options
}

/// Whether `word` (starting with `-`) is an option of `options` as clap takes it, read from its
/// bytes so a value that is not UTF-8 (`-C<bytes>`) does not hide a known name. A flag given a
/// value (`--porcelain=x`) is refused by clap, so it is not known here either.
fn is_known(options: &[KnownOption], word: &[u8]) -> bool {
    match word.strip_prefix(b"--") {
        Some(long) => long_option(options, long)
            .is_some_and(|option| option.takes_value || !long.contains(&b'=')),
        None => knows_letters(options, word.get(1..).unwrap_or_default()),
    }
}

/// The option `--name` or `--name=value` names; a name that is not UTF-8 names none.
fn long_option<'a>(options: &'a [KnownOption], long: &[u8]) -> Option<&'a KnownOption> {
    let name = long.split(|byte| *byte == b'=').next().unwrap_or_default();
    let name = std::str::from_utf8(name).ok()?;
    options
        .iter()
        .find(|option| option.long.as_deref() == Some(name))
}

/// `-abc`: every letter an option, up to one that takes a value, which the rest of the word is.
fn knows_letters(options: &[KnownOption], letters: &[u8]) -> bool {
    for letter in letters {
        let Some(option) = short_option(options, *letter) else {
            return false;
        };
        if option.takes_value {
            return true;
        }
    }
    true
}

fn short_option(options: &[KnownOption], letter: u8) -> Option<&KnownOption> {
    let letter = letter.is_ascii().then_some(char::from(letter))?;
    options.iter().find(|option| option.short == Some(letter))
}

/// Whether `word` is an option whose value is the next word: `--name value` or `-C value`, not
/// `--name=value` or `-Cvalue`.
fn takes_separate_value(options: &[KnownOption], word: &[u8]) -> bool {
    let option = match word {
        [b'-', b'-', long @ ..] if !long.contains(&b'=') => long_option(options, long),
        [b'-', letter] => short_option(options, *letter),
        _ => None,
    };
    option.is_some_and(|option| option.takes_value)
}

/// The subcommand of `command` that `word` names; a word that is not UTF-8 names none.
fn subcommand_named(command: &Command, word: Option<&str>) -> Option<Command> {
    command.find_subcommand(word?).cloned()
}
