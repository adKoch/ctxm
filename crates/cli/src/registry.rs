//! The registry file (ADR-004 decision 7): `ctxm_core::registry`, read and written whole. A
//! missing file is an empty registry; one that cannot be read is an error, never guessed. A write
//! goes to a new file beside it that is renamed into place, so the registry is replaced all or
//! nothing and a failed write leaves the old one.

mod registration;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use ctxm_core::registry::{parse_registry, render_registry, Registry, RegistryError};

pub use registration::Registration;

use crate::environment::Environment;
use crate::error::{shown, CliError};
use crate::replacement::{self, ReplaceError};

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
        let replaced = replacement::replace(&self.path, &render_registry(registry), None);
        replaced.map_err(|error| match error {
            ReplaceError::StagedPathTaken(staged) => self.staged_path_taken(&staged),
            ReplaceError::Failed(error) => self.not_saved(&error),
        })
    }

    fn staged_path_taken(&self, staged: &Path) -> CliError {
        CliError::Failed(format!(
            "cannot write the registry {}: something is already at its staged path {}, which was \
             left as it was; the registry is unchanged",
            shown(&self.path),
            shown(staged)
        ))
    }

    fn not_saved(&self, error: &std::io::Error) -> CliError {
        CliError::Failed(format!(
            "cannot write the registry {}: {error}; it is unchanged",
            shown(&self.path)
        ))
    }
}
