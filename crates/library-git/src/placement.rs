//! The files a copy plan adds, at their repository paths, and the check that nothing already
//! stands on them.

use std::collections::HashSet;

use ctxm_core::library::{check_relative, CopyPlan, WriteError};
use git2::{Index, IndexEntry, IndexTime, ObjectType, Oid};

use crate::library::{FRAGMENTS, TEMPLATES};

/// The git file mode of a regular, non-executable file.
const REGULAR_FILE: u32 = 0o100644;

/// One new file of the library: its path from the repository root and its content.
pub(crate) struct Placement<'a> {
    pub path: String,
    pub bytes: &'a [u8],
    pub id: Oid,
}

impl Placement<'_> {
    /// The index entry that records this file as committed (no stat data: git re-checks content).
    pub fn index_entry(&self) -> IndexEntry {
        IndexEntry {
            ctime: IndexTime::new(0, 0),
            mtime: IndexTime::new(0, 0),
            dev: 0,
            ino: 0,
            mode: REGULAR_FILE,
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
    let manifest = (
        format!("{TEMPLATES}/{}/template.toml", plan.template),
        plan.manifest.as_bytes(),
    );
    let fragments = plan.fragments.iter().map(|fragment| {
        (
            format!("{FRAGMENTS}/{}", fragment.path),
            fragment.bytes.as_slice(),
        )
    });
    plan_names(plan)?;
    Ok(std::iter::once(manifest)
        .chain(fragments)
        .map(|(path, bytes)| placement(path, bytes))
        .collect())
}

fn placement(path: String, bytes: &[u8]) -> Placement<'_> {
    let id = Oid::hash_object(ObjectType::Blob, bytes).expect("hashing a buffer cannot fail");
    Placement { path, bytes, id }
}

fn plan_names(plan: &CopyPlan) -> Result<(), WriteError> {
    let names = std::iter::once(&plan.template).chain(plan.fragments.iter().map(|f| &f.path));
    for name in names {
        check_relative(name)
            .map_err(|problem| WriteError::Failed(format!("the path {name:?}: {problem}")))?;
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
fn folders_of(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(position, _)| &path[..position])
}
