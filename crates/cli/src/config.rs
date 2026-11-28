//! The user's config file, `~/.config/ctxm/config.toml`. Its only key now is `library`.

use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{value, DocumentMut, Item};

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
    let mut document = read_document(file)?.unwrap_or_default();
    let text = library.to_str().ok_or_else(|| not_a_path(file))?;
    // `Table::insert` would reset the key's decor, the comment above `library` with it.
    *document.entry(LIBRARY_KEY).or_insert(Item::None) = value(text);
    create_parent(file)?;
    fs::write(file, document.to_string()).map_err(|error| CliError::io("write", file, &error))
}

fn read_document(file: &Path) -> Result<Option<DocumentMut>, CliError> {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(CliError::io("read", file, &error)),
    };
    let parsed = text.parse::<DocumentMut>();
    parsed
        .map(Some)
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
