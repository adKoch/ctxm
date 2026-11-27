//! Whether descriptor 1 was not open when ctxm started. Rust's runtime opens a missing standard
//! descriptor on the null device, for reading and writing, before `main` runs, so every write to
//! it succeeds and goes nowhere. A shell's `>/dev/null` opens the null device for writing only;
//! the null device opened any other way is what a stdout that was not open looks like from
//! inside. The flags are read from `/proc` (Linux, the flake's only systems).

use std::fs::{self, File, Metadata};
use std::os::fd::AsFd;
use std::os::unix::fs::{FileTypeExt, MetadataExt};

/// The bits of a descriptor's flags that say how it was opened (`O_ACCMODE`).
const ACCESS_MODE: u32 = 0o3;
/// Their value for a descriptor opened for writing only (`O_WRONLY`), as `>/dev/null` does.
const WRITE_ONLY: u32 = 0o1;

/// Stdout is the null device, not opened write-only by a redirect: it was not open. Flags that
/// cannot be read count as not open too, since what is printed reaches nobody either way.
pub fn stdout_was_not_open() -> bool {
    is_null_device() && access_mode() != Some(WRITE_ONLY)
}

fn is_null_device() -> bool {
    let (Some(stdout), Ok(null)) = (stdout_metadata(), fs::metadata("/dev/null")) else {
        return false;
    };
    stdout.file_type().is_char_device() && stdout.rdev() == null.rdev()
}

fn stdout_metadata() -> Option<Metadata> {
    let descriptor = std::io::stdout().as_fd().try_clone_to_owned().ok()?;
    File::from(descriptor).metadata().ok()
}

/// How descriptor 1 was opened, from `/proc/self/fdinfo/1`.
fn access_mode() -> Option<u32> {
    let fdinfo = fs::read_to_string("/proc/self/fdinfo/1").ok()?;
    access_mode_of(&fdinfo)
}

/// The access mode in the octal `flags:` line of a descriptor's fdinfo.
fn access_mode_of(fdinfo: &str) -> Option<u32> {
    let flags = fdinfo
        .lines()
        .find_map(|line| line.strip_prefix("flags:"))?;
    let flags = u32::from_str_radix(flags.trim(), 8).ok()?;
    Some(flags & ACCESS_MODE)
}

#[cfg(test)]
mod tests;
