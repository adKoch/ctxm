//! Which command a refused command line was for, so its refusal can name that command's own help
//! (`ctxm template release --help`). The words come from ctxm's own command tree, never from the
//! command line, so nothing typed reaches the hint.

use std::ffi::{OsStr, OsString};

use clap::{Command, CommandFactory};

use crate::cli::Cli;

/// The names of the commands `arguments` (the program's name first) reach, `ctxm` first. An
/// option's separate value is skipped, so `-C draft` is a directory, not the `draft` command; the
/// walk stops at a word that names none of the subcommands its command needs, where clap refused
/// the line, so `ctxm drfat show` points to `ctxm --help`, not to `show`'s.
pub fn of(arguments: &[OsString]) -> Vec<String> {
    let root = Cli::command();
    let mut command = root.clone();
    let mut path = vec![root.get_name().to_string()];
    let mut words = arguments.iter().skip(1);
    while let Some(word) = words.next() {
        match word.to_str() {
            Some("--") => break,
            Some(text) if takes_separate_value(&root, &command, text) => {
                words.next();
            }
            _ if is_option(word) => {}
            text => match subcommand_named(&command, text) {
                Some(subcommand) => {
                    path.push(subcommand.get_name().to_string());
                    command = subcommand;
                }
                None if command.has_subcommands() => break,
                None => {}
            },
        }
    }
    path
}

/// Whether `word` is an option, its value attached or not. Read from its bytes, so an option whose
/// value is not UTF-8 (`-C<bytes>`) is still one, not a word clap refused.
fn is_option(word: &OsStr) -> bool {
    word.as_encoded_bytes().starts_with(b"-")
}

/// The subcommand of `command` that `word` names; a word that is not UTF-8 names none.
fn subcommand_named(command: &Command, word: Option<&str>) -> Option<Command> {
    command.find_subcommand(word?).cloned()
}

/// Whether `word` is an option of `command` (or a global one of `root`) whose value is the next
/// word: `--name value` or `-C value`, not `--name=value` or `-Cvalue`.
fn takes_separate_value(root: &Command, command: &Command, word: &str) -> bool {
    let named = |candidate: &Command| -> bool {
        candidate.get_arguments().any(|argument| {
            let long = word
                .strip_prefix("--")
                .map(|long| argument.get_long() == Some(long));
            let short = short_option(word).map(|short| argument.get_short() == Some(short));
            (long.or(short) == Some(true)) && argument.get_action().takes_values()
        })
    };
    named(command) || named(root)
}

/// The letter of `-X` alone: a short option written with its value apart.
fn short_option(word: &str) -> Option<char> {
    let mut letters = word.strip_prefix('-')?.chars();
    match (letters.next(), letters.next()) {
        (Some(letter), None) if letter != '-' => Some(letter),
        _ => None,
    }
}
