//! What `template add` appends: one entry for a named file, placed by `--target` and `--as`, or
//! one per file of a named folder, each at its path in the folder with its format's merge type.

use std::path::Path;

use ctxm_core::library::{AuthoredEntry, AuthoredFile, FragmentSource, WrittenFragment};

use super::changed::AddedFragments;
use super::{file, folder};
use crate::commands::template::arguments::TemplateAddArguments;
use crate::error::{shown, CliError};

/// The merge type of a folder's files whose format has none, when `--merge-type` names none.
const FOLDER_MERGE_TYPE: &str = "replace";

pub(super) struct Addition {
    files: Vec<AuthoredFile>,
    /// How to add a file whose fragment path the template has, said in a refusal.
    remedy: &'static str,
}

impl Addition {
    /// Reads the named file or folder; ctxm reads nothing else (ADR-019 §5).
    /// A path that does not exist is named before the options a file needs (TSK-117).
    pub fn read(arguments: &TemplateAddArguments) -> Result<Self, CliError> {
        if is_missing(&arguments.file) {
            return Err(missing(&arguments.file));
        }
        if folder::is_folder(&arguments.file) {
            Self::of_folder(arguments)
        } else {
            Self::of_file(arguments)
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = AuthoredEntry> + '_ {
        self.files.iter().cloned().map(AuthoredEntry::File)
    }

    /// The executable bit of each added file, in the order of the entries.
    pub fn executables(&self) -> Vec<bool> {
        self.written().map(|fragment| fragment.executable).collect()
    }

    /// The added fragments' paths below `local/fragments/`, as `template`'s own.
    pub fn fragments_of(&self, template: &str) -> AddedFragments {
        let paths = self
            .written()
            .map(|fragment| format!("{template}/{}", fragment.path));
        AddedFragments {
            paths: paths.collect(),
            remedy: self.remedy,
        }
    }

    fn written(&self) -> impl Iterator<Item = &WrittenFragment> {
        self.files.iter().filter_map(|file| match &file.fragment {
            FragmentSource::Written(fragment) => Some(fragment),
            FragmentSource::Kept(_) => None,
        })
    }

    fn of_file(arguments: &TemplateAddArguments) -> Result<Self, CliError> {
        let (Some(target), Some(merge_type)) = (&arguments.target, &arguments.merge_type) else {
            return Err(file_options_missing());
        };
        let fragment = file::read(&arguments.file, arguments.fragment.as_deref())?;
        let file = AuthoredFile {
            target: target.clone(),
            merge_type: Some(merge_type.clone()),
            render: arguments.render,
            fragment: FragmentSource::Written(fragment),
        };
        Ok(Self {
            files: vec![file],
            remedy: "give another path with --as, ",
        })
    }

    fn of_folder(arguments: &TemplateAddArguments) -> Result<Self, CliError> {
        if arguments.target.is_some() || arguments.fragment.is_some() {
            return Err(file_options_given());
        }
        let other = arguments.merge_type.as_deref().unwrap_or(FOLDER_MERGE_TYPE);
        let fragments = folder::read(&arguments.file)?;
        let files = fragments.into_iter().map(|fragment| AuthoredFile {
            target: fragment.path.clone(),
            merge_type: Some(merge_type_of(&fragment.path, other).to_string()),
            render: arguments.render,
            fragment: FragmentSource::Written(fragment),
        });
        Ok(Self {
            files: files.collect(),
            remedy: "",
        })
    }
}

/// Known not to exist: a path that cannot be checked is left to the read, which says why.
fn is_missing(path: &Path) -> bool {
    path.try_exists().is_ok_and(|exists| !exists)
}

fn missing(path: &Path) -> CliError {
    CliError::Failed(format!(
        "{} does not exist; nothing was written",
        shown(path)
    ))
}

/// Its format's merge type (Markdown, TOML, JSON), else `other`.
fn merge_type_of<'a>(target: &str, other: &'a str) -> &'a str {
    AuthoredFile::format_merge_type(target).unwrap_or(other)
}

fn file_options_missing() -> CliError {
    CliError::Failed(
        "adding a file needs --target and --merge-type; nothing was written".to_string(),
    )
}

fn file_options_given() -> CliError {
    CliError::Failed(
        "--target and --as place one file; a folder's files keep their paths in it, nothing was \
         written"
            .to_string(),
    )
}

#[cfg(test)]
mod tests;
