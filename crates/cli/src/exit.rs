//! The exit codes every command uses (ADR-014), listed in `--help` and in `docs/cli.md`.

use std::process::ExitCode;

/// How a command ended. The same table feeds `--help`, so the two cannot disagree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    Ok,
    Error,
    Conflicts,
    Aborted,
}

impl ExitStatus {
    const ALL: [ExitStatus; 4] = [Self::Ok, Self::Error, Self::Conflicts, Self::Aborted];

    pub fn code(self) -> u8 {
        match self {
            Self::Ok => 0,
            Self::Error => 1,
            Self::Conflicts => 2,
            Self::Aborted => 3,
        }
    }

    fn meaning(self) -> &'static str {
        match self {
            Self::Ok => "success",
            Self::Error => "error (also a command line that could not be understood)",
            Self::Conflicts => "finished, but conflicts are left to resolve",
            Self::Aborted => "aborted by the user",
        }
    }
}

impl From<ExitStatus> for ExitCode {
    fn from(status: ExitStatus) -> Self {
        ExitCode::from(status.code())
    }
}

/// The "Exit codes" block of `--help`.
pub fn help_text() -> String {
    let lines: Vec<String> = ExitStatus::ALL
        .iter()
        .map(|status| format!("  {}  {}", status.code(), status.meaning()))
        .collect();
    format!("Exit codes:\n{}", lines.join("\n"))
}

#[cfg(test)]
mod tests;
