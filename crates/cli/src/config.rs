//! The user's config file, `~/.config/ctxm/config.toml`. Its only key now is `library`.

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Value};

use crate::error::{shown, CliError};
use crate::replacement::{self, ReplaceError};

const LIBRARY_KEY: &str = "library";

/// As many symbolic links as Linux follows in one path (`MAXSYMLINKS`).
const MOST_LINKS_FOLLOWED: usize = 40;

/// The library path the file names, or `None` when the file or the key is absent.
pub fn read_library(file: &Path) -> Result<Option<PathBuf>, CliError> {
    let Some(document) = read_document(file)? else {
        return Ok(None);
    };
    let Some(item) = document.get(LIBRARY_KEY) else {
        return Ok(None);
    };
    match item.as_str() {
        Some("") => Ok(None),
        Some(path) => absolute_path(file, path).map(Some),
        None => Err(not_a_path(file)),
    }
}

/// A relative path would mean something else from every directory, so the file may not hold one.
fn absolute_path(file: &Path, text: &str) -> Result<PathBuf, CliError> {
    let path = PathBuf::from(text);
    if path.is_absolute() {
        return Ok(path);
    }
    Err(CliError::io(
        "use",
        file,
        &"`library` must be an absolute path",
    ))
}

/// Stores the library path, keeping every other key and comment of the file; the file is
/// replaced all or nothing.
pub fn write_library(file: &Path, library: &Path) -> Result<(), CliError> {
    let before = read_text(file)?;
    let mut document = parse(file, before.as_deref().unwrap_or_default())?;
    let text = library.to_str().ok_or_else(|| not_a_path(file))?;
    set_library(file, &mut document, text)?;
    create_parent(file)?;
    let written = in_line_ends_of(before.as_deref(), document.to_string());
    replace(file, &written)
}

/// Sets the value of `library` in place; a `library` table is refused, as replacing it would
/// drop the keys it holds.
fn set_library(file: &Path, document: &mut DocumentMut, text: &str) -> Result<(), CliError> {
    // `Table::insert` would reset the key's decor, the comment above `library` with it.
    let item = document.entry(LIBRARY_KEY).or_insert(Item::None);
    if item.is_table_like() || item.is_array_of_tables() {
        return Err(a_table(file));
    }
    *item = with_decor_of(item, Value::from(text));
    Ok(())
}

/// `text` with the line ends the file had: the parser reads CRLF as LF, so a file that used CRLF
/// throughout would otherwise be rewritten whole. A file with mixed line ends keeps the parser's.
fn in_line_ends_of(before: Option<&str>, text: String) -> String {
    match before.is_some_and(only_crlf) {
        true => text.replace("\r\n", "\n").replace('\n', "\r\n"),
        false => text,
    }
}

fn only_crlf(text: &str) -> bool {
    let line_ends = text.matches('\n').count();
    line_ends > 0 && text.matches("\r\n").count() == line_ends
}

/// `new` dressed as `old` is: the space and the comment after a value stay when it is replaced.
fn with_decor_of(old: &Item, mut new: Value) -> Item {
    if let Some(decor) = old.as_value().map(|old| old.decor().clone()) {
        *new.decor_mut() = decor;
    }
    Item::Value(new)
}

/// Replaces the file where its content lives, at the end of its symbolic links, with its
/// permissions; a file the user may not write is refused, as writing it in place would be.
fn replace(file: &Path, text: &str) -> Result<(), CliError> {
    let target = content_path(file)?;
    refuse_unwritable(file, &target)?;
    let permissions = fs::metadata(&target).ok().map(|found| found.permissions());
    replacement::replace(&target, text, permissions.as_ref()).map_err(|error| match error {
        ReplaceError::StagedPathTaken(staged) => staged_path_taken(file, &staged),
        ReplaceError::Failed(error) => CliError::io("write", file, &error),
    })
}

/// The next run stages under another name, so running it again is all it takes.
fn staged_path_taken(file: &Path, staged: &Path) -> CliError {
    CliError::Failed(format!(
        "cannot write {}: something is already at its staged path {}, which was left as it was; \
         the config file is unchanged. Run the command again",
        shown(file),
        shown(staged)
    ))
}

/// The end of `file`'s chain of symbolic links, also where it does not exist yet: a dangling link
/// is written through, never replaced by a file of its own.
fn content_path(file: &Path) -> Result<PathBuf, CliError> {
    let mut path = file.to_path_buf();
    // One read more than the links followed: the last read finds the end of the chain.
    for _ in 0..=MOST_LINKS_FOLLOWED {
        match fs::read_link(&path) {
            Ok(target) => path = path.parent().unwrap_or(Path::new("")).join(target),
            Err(error) if not_a_link(&error) => return Ok(path),
            Err(error) => return Err(CliError::io("read", file, &error)),
        }
    }
    Err(CliError::io("write", file, &"too many symbolic links"))
}

/// What `read_link` says of a path that is no link: there is nothing there, or it is a file.
fn not_a_link(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidInput
    )
}

/// Refuses a file that exists and cannot be opened for writing (read-only, another user's):
/// the rename could replace it all the same. Opening it changes nothing.
fn refuse_unwritable(file: &Path, target: &Path) -> Result<(), CliError> {
    if fs::symlink_metadata(target).is_err() {
        return Ok(());
    }
    match fs::OpenOptions::new().write(true).open(target) {
        Ok(_) => Ok(()),
        Err(error) => Err(CliError::io("write", file, &error)),
    }
}

fn read_document(file: &Path) -> Result<Option<DocumentMut>, CliError> {
    read_text(file)?.map(|text| parse(file, &text)).transpose()
}

fn read_text(file: &Path) -> Result<Option<String>, CliError> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(CliError::io("read", file, &error)),
    }
}

fn parse(file: &Path, text: &str) -> Result<DocumentMut, CliError> {
    text.parse::<DocumentMut>()
        .map_err(|error| CliError::io("parse", file, &error.message()))
}

fn create_parent(file: &Path) -> Result<(), CliError> {
    let Some(parent) = file.parent() else {
        return Ok(());
    };
    fs::create_dir_all(parent).map_err(|error| CliError::io("create", parent, &error))
}

fn not_a_path(file: &Path) -> CliError {
    CliError::io("use", file, &"`library` must be a path in UTF-8 text")
}

fn a_table(file: &Path) -> CliError {
    CliError::io(
        "write",
        file,
        &"`library` is a table there, not a path; nothing was written",
    )
}

#[cfg(test)]
mod tests;
