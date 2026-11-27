//! A release that stopped after it began to write, where taking its writes back failed too: the
//! one `ReleaseError` after which something was written, so it names what is left and how to
//! remove it.

use std::fmt;

use super::writer::ReleaseError;
use crate::library::paths::escaped;
use crate::library::version::Version;
use crate::library::writer::WriteError;

/// What a stopped release leaves behind. At least one of `tag` and `file` is set; the branch
/// never holds the release's commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfinished {
    pub template: String,
    pub version: Version,
    /// Why the release stopped.
    pub cause: ReleaseError,
    /// The release's tag, still marking the release's commit, which no branch holds: the
    /// version cannot be released again until it is deleted.
    pub tag: Option<String>,
    /// The template's `template.toml`, which the working tree or the index may still hold with
    /// the released text.
    pub file: Option<String>,
}

impl fmt::Display for Unfinished {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the release `{}@{}` stopped ({}), and taking it back failed:",
            escaped(&self.template),
            self.version,
            stopped_because(&self.cause)
        )?;
        if let Some(tag) = &self.tag {
            write_tag_left(formatter, tag)?;
        }
        if let Some(file) = &self.file {
            write_file_left(formatter, file)?;
        }
        formatter.write_str(" then read the library again")
    }
}

/// The cause in a few words, without the "nothing was written" its own message ends in.
fn stopped_because(cause: &ReleaseError) -> String {
    match cause {
        ReleaseError::AlreadyReleased { .. } => "the version was tagged meanwhile".to_string(),
        ReleaseError::Write(WriteError::Stale { .. }) => {
            "the library changed since it was read".to_string()
        }
        ReleaseError::Write(WriteError::Failed(reason)) => {
            format!("the library could not be written: {}", escaped(reason))
        }
        _ => "the library refused it".to_string(),
    }
}

fn write_tag_left(formatter: &mut fmt::Formatter<'_>, tag: &str) -> fmt::Result {
    write!(
        formatter,
        " the tag `{}` is left on a commit no branch holds, delete that tag (`git tag -d`);",
        escaped(tag)
    )
}

fn write_file_left(formatter: &mut fmt::Formatter<'_>, file: &str) -> fmt::Result {
    write!(
        formatter,
        " `{}` may still hold the released text, check it and restore it from the branch \
         (`git restore --staged --worktree`);",
        escaped(file)
    )
}
