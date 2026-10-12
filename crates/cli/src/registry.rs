//! The registry file (ADR-004 decision 7): `ctxm_core::registry`, read and written whole. A
//! missing file is an empty registry; one that cannot be read is an error, never guessed. A write
//! goes to a new file beside it that is renamed into place, so the registry is replaced all or
//! nothing and a failed write leaves the old one.

mod registration;

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use ctxm_core::registry::{parse_registry, render_registry, Registry, RegistryError};

pub use registration::Registration;

use crate::environment::Environment;
use crate::error::{shown, CliError};

pub struct RegistryFile {
    path: PathBuf,
}

impl RegistryFile {
    /// The user's registry (`Environment::registry_file`).
    pub fn locate(environment: &Environment) -> Result<Self, CliError> {
        let path = environment.registry_file()?;
        Ok(Self { path })
    }

    pub fn load(&self) -> Result<Registry, CliError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => parse_registry(&text).map_err(|error| self.unusable(&error)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Registry::default()),
            Err(error) => Err(CliError::io("read the registry", &self.path, &error)),
        }
    }

    fn unusable(&self, error: &RegistryError) -> CliError {
        CliError::Failed(format!(
            "the registry {} cannot be used: {error}; nothing was written. Fix or remove the file \
             (it lists the projects `ctxm update --all` reaches)",
            shown(&self.path)
        ))
    }

    /// Replaces the file with `registry`, all or nothing.
    pub fn save(&self, registry: &Registry) -> Result<(), CliError> {
        let folder = self.path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(folder).map_err(|error| CliError::io("create", folder, &error))?;
        let staged = self.staged_path();
        let replaced = write_new(&staged, &render_registry(registry))
            .and_then(|()| fs::rename(&staged, &self.path));
        replaced.map_err(|error| self.not_saved(&staged, &error))
    }

    /// Unique per process, so two `ctxm` runs never write the same staged file.
    fn staged_path(&self) -> PathBuf {
        let mut name = self.path.clone().into_os_string();
        name.push(format!(".{}.new", std::process::id()));
        PathBuf::from(name)
    }

    fn not_saved(&self, staged: &Path, error: &std::io::Error) -> CliError {
        let _ = fs::remove_file(staged);
        CliError::Failed(format!(
            "cannot write the registry {}: {error}; it is unchanged",
            shown(&self.path)
        ))
    }
}

/// Creates `path` (never one that exists) with `text`, on the disk before it is renamed.
fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}
