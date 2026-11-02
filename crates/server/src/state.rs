//! What every request shares: the library's place, the registry, the port and token of this
//! start, and the lock that keeps the writes (a compose, a description save, a created or saved
//! template, a resolution) one at a time.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::secret::{random_hex, TOKEN_BYTES};
use crate::{LibraryPlace, RegistryReader, ServeError, Settings};

#[derive(Clone)]
pub struct AppState(Arc<Shared>);

struct Shared {
    library: LibraryPlace,
    registry: Box<dyn RegistryReader>,
    port: u16,
    token: String,
    writing: Mutex<()>,
}

impl AppState {
    pub fn new(settings: Settings, port: u16) -> Result<Self, ServeError> {
        let token = random_hex(TOKEN_BYTES)
            .ok_or_else(|| ServeError("the system gave no random bytes for the token".into()))?;
        Ok(Self(Arc::new(Shared {
            library: settings.library,
            registry: settings.registry,
            port,
            token,
            writing: Mutex::new(()),
        })))
    }

    pub fn library(&self) -> &LibraryPlace {
        &self.0.library
    }

    pub fn registry(&self) -> &dyn RegistryReader {
        self.0.registry.as_ref()
    }

    pub fn port(&self) -> u16 {
        self.0.port
    }

    pub fn token(&self) -> &str {
        &self.0.token
    }

    /// Held from planning a write to writing it, so a second write plans against the first's
    /// result. A panic in another write leaves nothing half done (writes are all or nothing), so
    /// a poisoned lock is taken over.
    pub fn writing(&self) -> MutexGuard<'_, ()> {
        self.0
            .writing
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
