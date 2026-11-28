//! What a command prints and to which stream: results to stdout, notes and errors to stderr,
//! colours only where the stream is a terminal (ADR-014).

use std::io::{IsTerminal, Write};

use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::location::LibraryLocation;
use crate::porcelain;
use crate::reviewed_run::ReviewedRun;
use crate::style::Style;

mod not_open;

pub struct Output {
    porcelain: bool,
    /// Descriptor 1 was not open at the start (unlike a pipe its reader closes later).
    not_open: bool,
    stdout: Style,
    stderr: Style,
}

impl Output {
    pub fn new(porcelain: bool, environment: &Environment) -> Self {
        let style = |is_terminal| Style::for_stream(is_terminal, environment.no_color, porcelain);
        Self {
            porcelain,
            not_open: not_open::stdout_was_not_open(),
            stdout: style(std::io::stdout().is_terminal()),
            stderr: style(std::io::stderr().is_terminal()),
        }
    }

    pub fn is_porcelain(&self) -> bool {
        self.porcelain
    }

    pub fn stdout_style(&self) -> Style {
        self.stdout
    }

    /// Refuses `run` when stdout was not open at the start: its review would reach nobody.
    pub fn ensure_open(&self, run: ReviewedRun) -> Result<(), CliError> {
        if self.not_open {
            return Err(CliError::OutputNotOpen(run));
        }
        Ok(())
    }

    /// Writes one line to stdout. A closed pipe (`| head`) ends the command quietly; any other
    /// write error is reported.
    pub fn line(&self, text: &str) -> Result<(), CliError> {
        let mut stdout = std::io::stdout().lock();
        writeln!(stdout, "{text}").map_err(write_failure)
    }

    /// Says which library is used: a `library` record on stdout for scripts, a note on stderr
    /// for people.
    pub fn announce_library(&self, location: &LibraryLocation) -> Result<(), CliError> {
        if self.porcelain {
            return self.line(&porcelain::library(location));
        }
        let origin = location.origin.label();
        self.note(&format!("library: {} ({origin})", shown(&location.path)));
        Ok(())
    }

    /// Writes `text` as given, one line on stderr (with `--porcelain` too): the one way to say a
    /// note, an error or an abort to people. It adds no prefix; nobody can act on a failure to
    /// print it.
    pub fn note(&self, text: &str) {
        let _ = writeln!(std::io::stderr(), "{text}");
    }

    pub fn report_error(&self, error: &CliError) {
        if *error != CliError::OutputClosed {
            self.note(&format!("{} {error}", self.stderr.red("error:")));
        }
    }
}

fn write_failure(error: std::io::Error) -> CliError {
    if error.kind() == std::io::ErrorKind::BrokenPipe {
        return CliError::OutputClosed;
    }
    CliError::Failed(format!("cannot write the output: {error}"))
}
