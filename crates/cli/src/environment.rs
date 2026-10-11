//! What the process environment says: home and XDG directories, `CTXM_LIBRARY`, `NO_COLOR`.
//! Read once at start, so everything below it is a plain function of this value (and testable).

use std::ffi::OsString;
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
        let data_home = self.base_directory(&self.xdg_data_home, ".local/share")?;
        Ok(data_home.join("ctxm").join("library"))
    }

    /// `~/.config/ctxm/config.toml`, with `XDG_CONFIG_HOME` in place of `~/.config` when set.
    pub fn config_file(&self) -> Result<PathBuf, CliError> {
        let config_home = self.base_directory(&self.xdg_config_home, ".config")?;
        Ok(config_home.join("ctxm").join("config.toml"))
    }

    fn base_directory(&self, xdg: &Option<PathBuf>, under_home: &str) -> Result<PathBuf, CliError> {
        if let Some(directory) = xdg.as_ref().filter(|directory| directory.is_absolute()) {
            return Ok(directory.clone());
        }
        let home = self.home.as_ref().ok_or(CliError::NoHomeDirectory)?;
        Ok(home.join(under_home))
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

#[cfg(test)]
mod tests;
