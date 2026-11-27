//! Tag files git cannot read. libgit2's listing of references skips such a file without an
//! error, and lists a line of `packed-refs` with the same name in its place: a damaged release
//! would read as no release, or as the commit it marked before it was moved. Looked up by its
//! name, the same file is an error, so each tag file is found here and looked up.

use std::fs;
use std::io;
use std::path::Path;

use git2::{ErrorClass, ErrorCode, Repository};

use super::tag::Unreadable;

/// Where git keeps each tag as a file of its own, below the repository's common folder.
const TAG_FOLDER: &str = "refs/tags";

/// The full reference name (`refs/tags/<name>`) of every tag file, nested ones too. A folder that
/// is a symlink is not followed, and a name that is not UTF-8 is left out: no template has one.
pub(super) fn tag_files(repository: &Repository) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    match collect(
        &repository.commondir().join(TAG_FOLDER),
        TAG_FOLDER,
        &mut names,
    ) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(names),
        found => found.map(|()| names),
    }
}

fn collect(folder: &Path, reference_prefix: &str, names: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let Some(name) = entry
            .file_name()
            .to_str()
            .map(|name| format!("{reference_prefix}/{name}"))
        else {
            continue;
        };
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &name, names)?;
        } else {
            names.push(name);
        }
    }
    Ok(())
}

/// Why the tag file of this name cannot be read, or `None` when git reads it. A name git refuses
/// as a reference (a space in it) is left to the listing, which reads such files.
pub(super) fn damage(repository: &Repository, reference_name: &str) -> Option<Unreadable> {
    let error = repository.find_reference(reference_name).err()?;
    match (error.code(), error.class()) {
        (ErrorCode::NotFound | ErrorCode::InvalidSpec, _) => None,
        (ErrorCode::GenericError, ErrorClass::Reference) => Some(Unreadable::DamagedFile),
        _ => Some(Unreadable::Failed(error)),
    }
}
