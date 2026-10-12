//! Writes the new content of a file to a temporary file next to its target.

use std::fs::{self, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::identity::FileId;
use crate::mode::{apply_mode, ExecuteBit};

/// The new content of one file.
pub(crate) struct Content<'a> {
    pub bytes: &'a [u8],
    pub execute: ExecuteBit,
}

/// A hidden sibling of `target` for `purpose` (`tmp`, `bak`); the process id and the serial keep
/// two runs and two steps apart.
pub(crate) fn sibling(target: &Path, purpose: &str, serial: usize) -> PathBuf {
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let hidden = format!(".{name}.ctxm-{purpose}-{}-{serial}", std::process::id());
    target.with_file_name(hidden)
}

/// Creates `staged` with the content and the right bits. It never overwrites a file (`create_new`)
/// and removes what it made when it fails. Returns the identity of the new file.
pub(crate) fn stage(
    staged: &Path,
    content: &Content<'_>,
    replaced: Option<&Metadata>,
) -> io::Result<Option<FileId>> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staged)?;
    let filled = fill(file, staged, content, replaced);
    if filled.is_err() {
        let _ = fs::remove_file(staged);
    }
    filled
}

fn fill(
    mut file: fs::File,
    staged: &Path,
    content: &Content<'_>,
    replaced: Option<&Metadata>,
) -> io::Result<Option<FileId>> {
    file.write_all(content.bytes)?;
    file.sync_all()?;
    apply_mode(staged, replaced, content.execute)?;
    Ok(FileId::of(&fs::symlink_metadata(staged)?))
}
