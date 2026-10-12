//! What the process environment says: home and XDG directories, `CTXM_LIBRARY`, `NO_COLOR`.
//! Read once at start, so everything below it is a plain function of this value (and testable).
//! Also the answers the user types: `read_answer` reads them from any input, stdin in the binary.

use std::ffi::OsString;
use std::io::BufRead;
use std::path::PathBuf;

use crate::error::CliError;

#[derive(Debug, Clone, Default)]
pub struct Environment {
    pub home: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_config_home: Option<PathBuf>,
    pub library: Option<PathBuf>,
    pub no_color: bool,
}

impl Environment {
    pub fn from_process() -> Self {
        Self {
            home: variable("HOME"),
            xdg_data_home: variable("XDG_DATA_HOME"),
            xdg_config_home: variable("XDG_CONFIG_HOME"),
            library: variable("CTXM_LIBRARY").map(made_absolute),
            no_color: variable("NO_COLOR").is_some(),
        }
    }

    /// `~/.local/share/ctxm/library`, with `XDG_DATA_HOME` in place of `~/.local/share` when set.
    pub fn default_library(&self) -> Result<PathBuf, CliError> {
        let data_home = self
            .base_directory(&self.xdg_data_home, ".local/share")
            .ok_or(CliError::NoHomeDirectory)?;
        Ok(data_home.join("ctxm").join("library"))
    }

    /// `~/.local/share/ctxm/registry.toml`, with `XDG_DATA_HOME` in place of `~/.local/share` when
    /// set: with the user's ctxm data, beside the default library and never inside one, so it is
    /// never committed, shared or synced (ADR-004 decision 7). Its own error: a library named by
    /// `CTXM_LIBRARY` does not help find it.
    pub fn registry_file(&self) -> Result<PathBuf, CliError> {
        let data_home = self
            .base_directory(&self.xdg_data_home, ".local/share")
            .ok_or(CliError::NoDataHome)?;
        Ok(data_home.join("ctxm").join("registry.toml"))
    }

    /// `~/.config/ctxm/config.toml`, with `XDG_CONFIG_HOME` in place of `~/.config` when set.
    pub fn config_file(&self) -> Result<PathBuf, CliError> {
        let config_home = self
            .base_directory(&self.xdg_config_home, ".config")
            .ok_or(CliError::NoHomeDirectory)?;
        Ok(config_home.join("ctxm").join("config.toml"))
    }

    /// The XDG directory when it is absolute, else `under_home` in the home directory; `None`
    /// without either.
    fn base_directory(&self, xdg: &Option<PathBuf>, under_home: &str) -> Option<PathBuf> {
        if let Some(directory) = xdg.as_ref().filter(|directory| directory.is_absolute()) {
            return Some(directory.clone());
        }
        self.home.as_ref().map(|home| home.join(under_home))
    }
}

/// Resolved against the current directory now, before `-C` moves it.
fn made_absolute(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

/// A variable's value; unset and empty both count as absent.
fn variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value: &OsString| !value.is_empty())
        .map(PathBuf::from)
}

/// One answer the user typed (on stdin): the line without its line break, invalid UTF-8
/// replaced; `None` at the end of the input. Nothing is trimmed: the caller decides what counts.
pub fn read_answer(input: &mut dyn BufRead) -> Result<Option<String>, CliError> {
    let mut line = Vec::new();
    let read = input
        .read_until(b'\n', &mut line)
        .map_err(|error| CliError::Failed(format!("cannot read the answer: {error}")))?;
    if read == 0 {
        return Ok(None);
    }
    let line = line.strip_suffix(b"\n").unwrap_or(&line);
    Ok(Some(String::from_utf8_lossy(line).into_owned()))
}

#[cfg(test)]
mod tests;
