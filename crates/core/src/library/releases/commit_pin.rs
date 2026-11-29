//! A template's commit pin opened in the library, and its refusal (REQ-010 A1.4, 4K): a commit
//! the library does not hold, an abbreviation that fits several commits, or text that is no
//! commit id. Every refusal names the template whose pin it is, so a project of several
//! templates says which pin to look at, and says what to do by where the commit came from. The
//! commit is echoed escaped and cut, as it may be a request's value of any length
//! (`.claude/rules/network-security.md` 3). The words are written here once, for every command
//! and adapter.

use std::fmt;

use super::{LibraryAtCommit, OpenCommitError, ReleaseStore};
use crate::library::names::Names;
use crate::library::store::StoreError;

/// The most characters of a refused commit a refusal prints, escapes counted, as `--yes`
/// echoes a plan identifier.
const SHOWN_COMMIT_LENGTH: usize = 64;

/// Where the commit of a pin came from, which decides what a refusal advises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinOrigin {
    /// Asked for now (`--commit`, a request): the user names another commit.
    Asked,
    /// Recorded by the project (its lock or its draft): the library or the pin is mended.
    Recorded,
}

/// Why the library cannot open the commit a pin names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitProblem {
    /// The library holds no commit with this id; a branch, a tag or a revision names none.
    NotHeld,
    /// The abbreviation fits several commits.
    Ambiguous,
    /// The text is not 4 to 40 hexadecimal digits. Only an adapter that reads the commit itself
    /// gives this (`CommitPin::refused`): `CommitPin::open` never does.
    NotACommitId,
}

/// A template's commit pin as written: the template, the commit text and where it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitPin<'a> {
    pub template: &'a str,
    pub commit: &'a str,
    pub origin: PinOrigin,
}

/// A commit pin the library cannot open, with the template that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitPinRefusal {
    pub template: String,
    pub commit: String,
    pub origin: PinOrigin,
    pub problem: CommitProblem,
}

/// Why a commit pin was not opened: refused, or the store could not answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PinOpenError {
    Refused(CommitPinRefusal),
    Store(StoreError),
}

impl CommitPin<'_> {
    /// The library at the commit the pin names, by the commit's full id. Nothing is read when
    /// it is refused.
    pub(crate) fn open<'s>(
        &self,
        store: &'s dyn ReleaseStore,
    ) -> Result<LibraryAtCommit<'s>, PinOpenError> {
        match store.open_commit(self.commit) {
            Ok(Some(opened)) => Ok(opened),
            Ok(None) => Err(PinOpenError::Refused(self.refused(CommitProblem::NotHeld))),
            Err(OpenCommitError::Ambiguous { .. }) => Err(PinOpenError::Refused(
                self.refused(CommitProblem::Ambiguous),
            )),
            Err(OpenCommitError::Store(error)) => Err(PinOpenError::Store(error)),
        }
    }

    /// The refusal of this pin for `problem`, for an adapter that opened the commit itself.
    pub fn refused(&self, problem: CommitProblem) -> CommitPinRefusal {
        CommitPinRefusal {
            template: self.template.to_string(),
            commit: self.commit.to_string(),
            origin: self.origin,
            problem,
        }
    }
}

impl CommitPinRefusal {
    /// The words with the template and the commit shown as `names` says: escaped for a line,
    /// as they are for a field its adapter escapes (`LibraryError::raw_message`).
    pub(crate) fn message(&self, names: Names) -> String {
        let commit = names.cut(&self.commit, SHOWN_COMMIT_LENGTH);
        let problem = match self.origin {
            PinOrigin::Asked => asked(self.problem, &commit),
            PinOrigin::Recorded => recorded(self.problem, &commit),
        };
        format!("template {}: {problem}", names.quoted(&self.template))
    }
}

impl fmt::Display for CommitPinRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message(Names::Escaped))
    }
}

/// A commit asked for now: the user names another.
fn asked(problem: CommitProblem, commit: &str) -> String {
    const NAME_A_COMMIT: &str = "name a commit by its id, never a branch, a tag or a revision";
    match problem {
        CommitProblem::NotHeld => {
            format!("the library holds no commit `{commit}`; {NAME_A_COMMIT}")
        }
        CommitProblem::Ambiguous => ambiguous_asked(commit),
        CommitProblem::NotACommitId => {
            format!("`{commit}` is not a commit id (4 to 40 hexadecimal digits); {NAME_A_COMMIT}")
        }
    }
}

/// The sentence for an abbreviation that fits several commits, given `commit` as it is to be
/// shown; also the words of the store's own `OpenCommitError::Ambiguous`.
pub(super) fn ambiguous_asked(commit: &str) -> String {
    format!("the commit id \"{commit}\" is ambiguous in the library; use more digits")
}

/// A commit the project recorded: the refusal says it is this template's pin, since the user
/// may have named another template, and how to mend it.
fn recorded(problem: CommitProblem, commit: &str) -> String {
    const PINNED: &str = "the project pins the template to";
    match problem {
        CommitProblem::NotHeld => format!(
            "{PINNED} the commit `{commit}`, which the library does not hold; restore that commit \
             from a copy of the library"
        ),
        CommitProblem::Ambiguous => format!(
            "{PINNED} the commit id \"{commit}\", which is ambiguous in the library; write the \
             pin with more digits"
        ),
        CommitProblem::NotACommitId => format!(
            "{PINNED} `{commit}`, which is not a commit id (4 to 40 hexadecimal digits); write \
             the pin as a commit id"
        ),
    }
}

impl std::error::Error for CommitPinRefusal {}
