//! What a command prints and to which stream: results to stdout, notes and errors to stderr,
//! colours only where the stream is a terminal (ADR-014).

use std::io::IsTerminal;

use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::location::LibraryLocation;
use crate::porcelain;
use crate::style::Style;

pub struct Output {
    porcelain: bool,
    stdout: Style,
    stderr: Style,
}

impl Output {
    pub fn new(porcelain: bool, environment: &Environment) -> Self {
        let style = |is_terminal| Style::for_stream(is_terminal, environment.no_color, porcelain);
        Self {
            porcelain,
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

    pub fn line(&self, text: &str) {
        println!("{text}");
    }

    /// Says which library is used: a `library` record on stdout for scripts, a note on stderr
    /// for people.
    pub fn announce_library(&self, location: &LibraryLocation) {
        if self.porcelain {
            self.line(&porcelain::library(location));
        } else {
            let origin = location.origin.label();
            eprintln!("library: {} ({origin})", shown(&location.path));
        }
    }

    pub fn report_error(&self, error: &CliError) {
        eprintln!("{} {error}", self.stderr.red("error:"));
    }
}
