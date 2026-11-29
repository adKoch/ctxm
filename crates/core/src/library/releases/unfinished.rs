//! A release that stopped after it began to write, where taking its writes back failed too: the
//! one `ReleaseError` after which something was written, so it names what is left and how to
//! remove it.

use std::fmt;

use super::writer::{NewRelease, ReleaseError};
use crate::library::paths::escaped;
use crate::library::version::Version;
use crate::library::writer::WriteError;

/// What a stopped release leaves behind. Only `ReleaseError::stopped` makes one, and keeps its
/// two rules: at least one of the tag and the file is left, and the cause is never itself an
/// unfinished release. The branch never holds the release's commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfinished {
    template: String,
    version: Version,
    cause: ReleaseError,
    left: LeftBehind,
}

/// What a store could not take back of a release it stopped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftBehind {
    /// The release's tag, still marking the release's commit, which no branch holds: the
    /// version cannot be released again until it is deleted.
    pub tag: Option<String>,
    /// The template's `template.toml`, which the working tree or the index may still hold with
    /// the released text.
    pub file: Option<String>,
}

impl ReleaseError {
    /// What a release that stopped for `cause` answers once the store tried to take its writes
    /// back, leaving `left`: the cause alone when nothing is left, whose words say that nothing
    /// was written, and `Unfinished` naming what is left otherwise.
    pub fn stopped(release: &NewRelease, cause: Self, left: LeftBehind) -> Self {
        if left.tag.is_none() && left.file.is_none() {
            return cause;
        }
        let (cause, left) = first_cause_and_all_left(cause, left);
        Self::Unfinished(Box::new(Unfinished {
            template: release.template.to_string(),
            version: release.version.clone(),
            cause,
            left,
        }))
    }
}

/// Why the release stopped first, and all that is left: a cause that is an unfinished release
/// has a cause of its own and left what it left, which stays named.
fn first_cause_and_all_left(cause: ReleaseError, left: LeftBehind) -> (ReleaseError, LeftBehind) {
    match cause {
        ReleaseError::Unfinished(earlier) => {
            let left = LeftBehind {
                tag: left.tag.or(earlier.left.tag),
                file: left.file.or(earlier.left.file),
            };
            first_cause_and_all_left(earlier.cause, left)
        }
        cause => (cause, left),
    }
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
        if let Some(tag) = &self.left.tag {
            write_tag_left(formatter, tag)?;
        }
        if let Some(file) = &self.left.file {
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
