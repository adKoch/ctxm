//! The port through which the core reads the library (ADR-002, ADR-005).

use std::fmt;

/// Read access to the library's templates and fragments. The git adapter (TSK-012) implements it;
/// paths and names are library-relative with `/` separators and are checked by the core before
/// they reach the store, so an adapter never sees `..` or an absolute path from a template.
pub trait LibraryStore {
    /// The text of the template's `template.toml`, or `None` when the library has no such template.
    fn read_template(&self, name: &str) -> Result<Option<String>, StoreError>;

    /// Whether the library holds a fragment (file or directory) at this path.
    fn fragment_exists(&self, path: &str) -> Result<bool, StoreError>;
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
