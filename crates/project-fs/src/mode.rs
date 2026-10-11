//! Permission bits of written files (TSK-025 sets the pattern: the umask is respected).

use std::fs::Metadata;
use std::io;
use std::path::Path;

/// Whether any execute bit is set. Where the platform has none, no file is executable.
#[cfg(unix)]
pub(crate) fn is_executable(metadata: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
pub(crate) fn is_executable(_metadata: &Metadata) -> bool {
    false
}

/// Gives the staged file the bits it needs. A file that replaces another keeps the other's bits
/// (only content changes); an executable file gets an execute bit wherever it has the read bit,
/// as git's checkout does, so the umask is never widened. A plain file is left as the umask made
/// it. An existing executable is never made plain here: a change of content is not a chmod.
#[cfg(unix)]
pub(crate) fn apply_mode(
    staged: &Path,
    replaced: Option<&Metadata>,
    executable: bool,
) -> io::Result<()> {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    let created = fs::metadata(staged)?.permissions().mode() & 0o777;
    let kept = replaced.map_or(created, |old| old.permissions().mode() & 0o777);
    let wanted = if executable {
        kept | (kept & 0o444) >> 2
    } else {
        kept
    };
    if wanted == created {
        return Ok(());
    }
    fs::set_permissions(staged, fs::Permissions::from_mode(wanted))
}

#[cfg(not(unix))]
pub(crate) fn apply_mode(
    _staged: &Path,
    _replaced: Option<&Metadata>,
    _executable: bool,
) -> io::Result<()> {
    Ok(())
}
