//! The one file `template add <name> <file>` reads: its bytes and its executable bit.

use std::path::Path;

use ctxm_core::library::WrittenFragment;

use crate::error::{shown, CliError};

/// The file as the fragment at `path` (`--as`), or at the file's name.
pub(super) fn read(file: &Path, path: Option<&str>) -> Result<WrittenFragment, CliError> {
    let path = match path {
        Some(path) => path.to_string(),
        None => file_name(file)?,
    };
    let bytes = std::fs::read(file).map_err(|error| CliError::io("read", file, &error))?;
    let metadata = std::fs::metadata(file).map_err(|error| CliError::io("read", file, &error))?;
    Ok(WrittenFragment {
        path,
        bytes,
        executable: is_executable(&metadata),
    })
}

fn file_name(file: &Path) -> Result<String, CliError> {
    let name = file.file_name().and_then(|name| name.to_str());
    name.map(str::to_string).ok_or_else(|| {
        CliError::Failed(format!(
            "cannot name a fragment after {}; give its path with --as",
            shown(file)
        ))
    })
}

#[cfg(unix)]
pub(super) fn is_executable(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
pub(super) fn is_executable(_metadata: &std::fs::Metadata) -> bool {
    false
}
