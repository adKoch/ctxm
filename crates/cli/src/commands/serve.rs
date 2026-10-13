//! `ctxm serve [--port <n>]`: the local server with the web UI (ADR-002, ADR-008, ADR-009). The
//! library is found as every command finds it, once at the start; the registry is read on each
//! request. Prints the UI's address with this start's token and never opens a browser: passing
//! the address to one would show the token in the process list to other local users.

use std::io::Write;

use ctxm_core::registry::Registry;
use ctxm_server::{LibraryPlace, RegistryReader, Server, Settings};

use super::ensure_exists;
use crate::environment::Environment;
use crate::error::CliError;
use crate::exit::ExitStatus;
use crate::location;
use crate::output::Output;
use crate::porcelain;
use crate::registry::RegistryFile;

pub fn run(port: u16, environment: &Environment, output: &Output) -> Result<ExitStatus, CliError> {
    let location = location::resolve(environment)?;
    output.announce_library(&location)?;
    ensure_exists(&location)?;
    let settings = Settings {
        library: LibraryPlace {
            path: location.path,
            origin: location.origin.label(),
        },
        registry: Box::new(RegistryFile::locate(environment)?),
        port,
    };
    let server = Server::bind(settings).map_err(failed)?;
    note_without_web_ui();
    print_address(&server, output)?;
    server.run().map_err(failed)?;
    Ok(ExitStatus::Ok)
}

/// The address alone, or with `--porcelain` its `serving` record.
fn print_address(server: &Server, output: &Output) -> Result<(), CliError> {
    if output.is_porcelain() {
        let record = porcelain::serving(&server.address(), server.port(), server.token());
        return output.line(&record);
    }
    output.line(&server.address())
}

impl RegistryReader for RegistryFile {
    fn read(&self) -> Result<Registry, String> {
        self.load().map_err(|error| error.to_string())
    }
}

fn failed(error: ctxm_server::ServeError) -> CliError {
    CliError::Failed(error.to_string())
}

/// A binary built by `cargo` alone, without `scripts/build.sh`, holds no web UI; the API still
/// answers.
fn note_without_web_ui() {
    if !ctxm_server::has_web_ui() {
        let _ = writeln!(
            std::io::stderr(),
            "note: this ctxm was built without its web UI (scripts/build.sh builds it); only the API answers"
        );
    }
}
