//! The executable mark of a file a review changes, one word for every review's records and
//! the release's human review alike.

/// A mark that changes alone leaves the content's diff empty, so `Cleared` is a state of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Plain,
    Executable,
    /// Left without the executable mark the file had (TSK-045).
    Cleared,
}

impl FileMode {
    /// `Executable` for a file left executable, else `Cleared` when the change takes the mark
    /// away, else `Plain`.
    pub fn of(executable: bool, clears_executable: bool) -> Self {
        match (executable, clears_executable) {
            (true, _) => Self::Executable,
            (false, true) => Self::Cleared,
            (false, false) => Self::Plain,
        }
    }

    /// The fixed word of the records' mode field (`docs/cli.md`): `plain`, `executable` or
    /// `cleared`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Executable => "executable",
            Self::Cleared => "cleared",
        }
    }
}
