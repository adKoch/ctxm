//! The port through which the core reads the library (ADR-002, ADR-005). Its releases and its
//! past are read through the versions port beside it (`releases.rs`).

use std::fmt;

/// Read access to the library's templates and fragments. The git adapter (`ctxm-library-git`)
/// implements it. Paths and names are in the canonical form of `check_relative`, checked by the
/// core before they reach the store, and are relative to the section of the template that refers
/// to them (`local/` now, `sub/<name>/` later); the store sees no `..`, `\`, absolute path or
/// control character.
pub trait LibraryStore {
    /// The text of the template's `template.toml`, or `None` when the library has no such template.
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError>;

    /// Whether the library holds a fragment (file or directory) at this path.
    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError>;

    /// The bytes of the fragment file at this path, or `None` when there is no such file.
    fn read_fragment(&self, path: &str) -> Result<Option<Vec<u8>>, StoreError>;

    /// Whether the fragment file at this path is executable (a hook script, a skill helper); `false`
    /// for a plain file, a directory and when there is no such file. It fails where `read_fragment`
    /// fails for the path (the git adapter: a symlink). Join by copy keeps it (REQ-001 P1).
    fn is_executable(&self, path: &str) -> Result<bool, StoreError>;

    /// The paths (each a full fragment path, sorted) of every file below the directory fragment
    /// at this path, at any depth; empty when the path is a file or does not exist. Join by copy
    /// needs it to copy a directory fragment such as a skill.
    fn list_fragment_files(&self, directory: &str) -> Result<Vec<String>, StoreError>;

    /// The names of all templates of the section, sorted.
    fn list_templates(&self) -> Result<Vec<String>, StoreError>;

    /// The text of `local/presets/<name>.toml`, or `None` when the library has no such preset.
    /// The core validates `name` (`check_preset_name`) before it reaches the store.
    fn read_preset(&self, _name: &str) -> Result<Option<String>, StoreError> {
        Ok(None)
    }

    /// The names of all library-level presets in `local/presets/`, sorted (without `.toml`).
    fn list_presets(&self) -> Result<Vec<String>, StoreError> {
        Ok(Vec::new())
    }
}

/// The store could not answer (an unreadable repository, for example); not a problem of a template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the library could not be read: {}", self.0)
    }
}

impl std::error::Error for StoreError {}
