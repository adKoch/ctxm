//! Permission bits of written files (TSK-025 sets the pattern: the umask is respected).

use std::fs::Metadata;
use std::io;
use std::path::Path;

use ctxm_core::history::FileChange;

/// What a write does to the execute bits of its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExecuteBit {
    /// The file is executable: add x wherever r is set.
    Add,
    /// A change of content is not a chmod: an existing x stays, a new file gets the umask's bits.
    Keep,
    /// An unapply gives back a plain original (`FileChange::clears_executable`, ADR-016): every
    /// x goes, the other bits stay.
    Clear,
}

impl ExecuteBit {
    /// The bit a plan's write asks for; `executable` is the write's flag.
    pub(crate) fn of(change: &FileChange, executable: bool) -> Self {
        if executable {
            Self::Add
        } else if change.clears_executable() {
            Self::Clear
        } else {
            Self::Keep
        }
    }

    #[cfg(unix)]
    fn applied_to(self, mode: u32) -> u32 {
        match self {
            Self::Add => mode | (mode & 0o444) >> 2,
            Self::Keep => mode,
            Self::Clear => mode & !0o111,
        }
    }
}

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
/// it. An existing executable is made plain only by `ExecuteBit::Clear`.
#[cfg(unix)]
pub(crate) fn apply_mode(
    staged: &Path,
    replaced: Option<&Metadata>,
    bit: ExecuteBit,
) -> io::Result<()> {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    let created = fs::metadata(staged)?.permissions().mode() & 0o777;
    let kept = replaced.map_or(created, |old| old.permissions().mode() & 0o777);
    let wanted = bit.applied_to(kept);
    if wanted == created {
        return Ok(());
    }
    fs::set_permissions(staged, fs::Permissions::from_mode(wanted))
}

#[cfg(not(unix))]
pub(crate) fn apply_mode(
    _staged: &Path,
    _replaced: Option<&Metadata>,
    _bit: ExecuteBit,
) -> io::Result<()> {
    Ok(())
}
