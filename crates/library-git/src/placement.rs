//! The files a copy plan adds, at their repository paths, and the check that nothing already
//! stands on them.

use std::collections::HashSet;

use ctxm_core::library::{check_relative, CopyPlan, WriteError};
use git2::{Index, IndexEntry, IndexTime, ObjectType, Oid};

use crate::library::{FRAGMENTS, TEMPLATES};

/// The git file mode of a regular, non-executable file.
const REGULAR_FILE: u32 = 0o100644;
/// The git file mode of an executable regular file.
pub(crate) const EXECUTABLE_FILE: u32 = 0o100755;

/// One new file of the library: its path from the repository root, its content and whether it
/// is executable.
pub(crate) struct Placement<'a> {
    pub path: String,
    pub bytes: &'a [u8],
    pub id: Oid,
    pub executable: bool,
}

impl Placement<'_> {
    fn mode(&self) -> u32 {
        if self.executable {
            EXECUTABLE_FILE
        } else {
            REGULAR_FILE
        }
    }

    /// The index entry that records this file as committed (no stat data: git re-checks content).
    pub fn index_entry(&self) -> IndexEntry {
        IndexEntry {
            ctime: IndexTime::new(0, 0),
            mtime: IndexTime::new(0, 0),
            dev: 0,
            ino: 0,
            mode: self.mode(),
            uid: 0,
            gid: 0,
            file_size: u32::try_from(self.bytes.len()).unwrap_or(u32::MAX),
            id: self.id,
            flags: 0,
            flags_extended: 0,
            path: self.path.clone().into_bytes(),
        }
    }
}

/// The plan's files: `template.toml` first, then the fragments. The names are checked again here
/// because the port can be handed a plan the core did not compose.
pub(crate) fn placements(plan: &CopyPlan) -> Result<Vec<Placement<'_>>, WriteError> {
    let manifest = placement(
        format!("{TEMPLATES}/{}/template.toml", plan.template),
        plan.manifest.as_bytes(),
        false,
    );
    let fragments = plan.fragments.iter().map(|fragment| {
        placement(
            format!("{FRAGMENTS}/{}", fragment.path),
            &fragment.bytes,
            fragment.executable,
        )
    });
    plan_names(plan)?;
    Ok(std::iter::once(manifest).chain(fragments).collect())
}

/// The file at `path` with `bytes`, identified by the blob id they hash to: nothing is written to
/// the object database here.
pub(crate) fn placement(path: String, bytes: &[u8], executable: bool) -> Placement<'_> {
    let id = Oid::hash_object(ObjectType::Blob, bytes).expect("hashing a buffer cannot fail");
    Placement {
        path,
        bytes,
        id,
        executable,
    }
}

/// The name goes into the reason raw: `WriteError` escapes the whole reason when it is printed.
fn plan_names(plan: &CopyPlan) -> Result<(), WriteError> {
    let names = std::iter::once(&plan.template).chain(plan.fragments.iter().map(|f| &f.path));
    for name in names {
        check_relative(name)
            .map_err(|problem| WriteError::Failed(format!("the path `{name}`: {problem}")))?;
    }
    Ok(())
}

/// The first entry of `index` that a placement would replace, sit inside, or sit under; adding the
/// placement to the index would drop such an entry silently.
pub(crate) fn occupied_in(index: &Index, files: &[Placement<'_>]) -> Option<String> {
    let new_paths: HashSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let folders: HashSet<&str> = files
        .iter()
        .flat_map(|file| folders_of(&file.path))
        .collect();
    index
        .iter()
        .map(|entry| String::from_utf8_lossy(&entry.path).into_owned())
        .find(|path| {
            new_paths.contains(path.as_str())
                || folders.contains(path.as_str())
                || folders_of(path).any(|folder| new_paths.contains(folder))
        })
}

/// `a/b/c` has the folders `a` and `a/b`.
pub(crate) fn folders_of(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(position, _)| &path[..position])
}
