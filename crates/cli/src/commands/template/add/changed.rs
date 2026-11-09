//! Adding never changes another entry (editing one is out of the command's reach, REQ-004 §3.1).
//! An edit plan may replace a file the template's entries use, or put a new file into a folder
//! one of them uses, which that entry would then deliver too; both are refused.

use ctxm_core::library::{escaped, LibraryStore};
use ctxm_library_git::GitLibrary;

use crate::error::CliError;

/// The fragments an addition writes, as paths below `local/fragments/`.
pub(super) struct AddedFragments {
    pub paths: Vec<String>,
    /// How to add a file anyway, said in a refusal; empty when there is no other way.
    pub remedy: &'static str,
}

/// Checks every added path, whether or not its bytes differ from what is stored: a path the
/// library has is another entry's file.
pub(super) fn refuse_changed_entries(
    library: &GitLibrary,
    added: &AddedFragments,
    kept: &[String],
) -> Result<(), CliError> {
    for path in &added.paths {
        if library.fragment_exists(path)? {
            return Err(replaced_fragment(path, added.remedy));
        }
        if let Some(folder) = kept.iter().find(|folder| is_inside(path, folder)) {
            return Err(entered_folder(path, folder, added.remedy));
        }
    }
    Ok(())
}

fn is_inside(path: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('/');
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
}

fn replaced_fragment(path: &str, remedy: &str) -> CliError {
    CliError::Failed(format!(
        "the template already has the fragment `{}`; {remedy}nothing was written",
        escaped(path)
    ))
}

fn entered_folder(path: &str, folder: &str, remedy: &str) -> CliError {
    CliError::Failed(format!(
        "the fragment `{}` would land in the folder `{}`, which an entry of the template already \
         uses; {remedy}nothing was written",
        escaped(path),
        escaped(folder)
    ))
}

#[cfg(test)]
mod tests;
