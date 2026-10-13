//! The local server of `ctxm serve` (ADR-002, ADR-008, ADR-009): answers the API contract
//! (`docs/api/openapi.yaml`) from the local library and the registered projects through the same
//! core functions as the CLI, and serves the web UI built into the binary. It is an adapter: no
//! content logic lives here, every read and write goes through the core and the local adapters
//! (`ctxm-library-git`, `ctxm-project-fs`). Security rules: `docs/api/README.md`, Security.

mod api;
mod denylist;
mod guard;
mod secret;
mod state;
mod web_ui;

use std::fmt;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;

use ctxm_core::registry::Registry;

use state::AppState;

/// Where the library is and which source named it (`environment`, `config` or `default`), as
/// the CLI found it when the server started.
pub struct LibraryPlace {
    pub path: PathBuf,
    pub origin: &'static str,
}

/// Reads the user's registry of projects, fresh for each request, so a project applied while the
/// server runs is listed. The error is a message, already escaped.
pub trait RegistryReader: Send + Sync {
    fn read(&self) -> Result<Registry, String>;
}

/// What `ctxm serve` starts the server with.
pub struct Settings {
    pub library: LibraryPlace,
    pub registry: Box<dyn RegistryReader>,
    /// The port on 127.0.0.1; 0 lets the system choose a free one.
    pub port: u16,
}

/// A server listening on 127.0.0.1, not answering yet.
pub struct Server {
    listener: TcpListener,
    state: AppState,
}

impl Server {
    /// Listens on 127.0.0.1 only (ADR-008) and makes the token of this start.
    pub fn bind(settings: Settings) -> Result<Self, ServeError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, settings.port))
            .map_err(|error| ServeError::cannot_listen(settings.port, &error))?;
        let port = listener.local_addr().map_err(ServeError::from)?.port();
        let state = AppState::new(settings, port)?;
        Ok(Self { listener, state })
    }

    /// The UI's address with the token in the fragment, which a browser never sends.
    pub fn address(&self) -> String {
        format!("http://127.0.0.1:{}/#token={}", self.port(), self.token())
    }

    /// The port it listens on: the one asked for, or the one the system chose for 0.
    pub fn port(&self) -> u16 {
        self.state.port()
    }

    /// This start's token, which every API request carries (`Authorization: Bearer`).
    pub fn token(&self) -> &str {
        self.state.token()
    }

    /// Answers requests until the process ends.
    pub fn run(self) -> Result<(), ServeError> {
        self.listener.set_nonblocking(true)?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()?;
        runtime.block_on(serve(self.listener, self.state))
    }
}

async fn serve(listener: TcpListener, state: AppState) -> Result<(), ServeError> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    axum::serve(listener, guard::app(state)).await?;
    Ok(())
}

/// Whether this binary holds the web UI (`scripts/build.sh` builds it before the Rust crates).
pub fn has_web_ui() -> bool {
    web_ui::is_built()
}

/// Why the server could not start or stopped; the message is escaped.
#[derive(Debug)]
pub struct ServeError(String);

impl ServeError {
    fn cannot_listen(port: u16, error: &std::io::Error) -> Self {
        Self(format!("cannot listen on 127.0.0.1:{port}: {error}"))
    }
}

impl From<std::io::Error> for ServeError {
    fn from(error: std::io::Error) -> Self {
        Self(format!("the server failed: {error}"))
    }
}

impl fmt::Display for ServeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ServeError {}
