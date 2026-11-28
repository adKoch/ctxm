//! The user's config file, `~/.config/ctxm/config.toml`. Its only key now is `library`.

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, Value};

use crate::error::CliError;

const LIBRARY_KEY: &str = "library";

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

/// Stores the library path, keeping every other key and comment of the file.
pub fn write_library(file: &Path, library: &Path) -> Result<(), CliError> {
    let before = read_text(file)?;
    let mut document = parse(file, before.as_deref().unwrap_or_default())?;
    let text = library.to_str().ok_or_else(|| not_a_path(file))?;
    // `Table::insert` would reset the key's decor, the comment above `library` with it.
    let item = document.entry(LIBRARY_KEY).or_insert(Item::None);
    let replaced = with_decor_of(item, Value::from(text));
    *item = replaced;
    create_parent(file)?;
    let written = in_line_ends_of(before.as_deref(), document.to_string());
    fs::write(file, written).map_err(|error| CliError::io("write", file, &error))
}

/// `text` with the line ends the file had: the parser reads CRLF as LF, so a file that used CRLF
/// would otherwise be rewritten whole.
fn in_line_ends_of(before: Option<&str>, text: String) -> String {
    match before.is_some_and(|before| before.contains("\r\n")) {
        true => text.replace("\r\n", "\n").replace('\n', "\r\n"),
        false => text,
    }
}

/// `new` dressed as `old` is: the space and the comment after a value stay when it is replaced.
fn with_decor_of(old: &Item, mut new: Value) -> Item {
    if let Some(decor) = old.as_value().map(|old| old.decor().clone()) {
        *new.decor_mut() = decor;
    }
    Item::Value(new)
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

#[cfg(test)]
mod tests;
