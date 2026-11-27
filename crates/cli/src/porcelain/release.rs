//! The records of `template release` (D4): the release planned, one record per file it changes,
//! and the release stored. The human review (`commands/template/release/review.rs`) names a
//! file and its executable mark through `file_path` and `FileMode` too, so the two
//! cannot disagree.

use ctxm_core::library::{NewRelease, Release, ReleasePlan, ReviewedFile, TemplateFile};

use super::record;

/// `release <template> <version> <since> <identifier>`: the release planned; `since` is the
/// latest version before it, empty for a first release.
pub fn release(plan: &ReleasePlan) -> String {
    let planned = plan.release();
    let version = planned.version.to_string();
    let since = plan
        .since()
        .map(|latest| latest.version.to_string())
        .unwrap_or_default();
    let fields = [planned.template.as_str(), &version, &since, plan.id()];
    record("release", &fields)
}

/// `release-file <template|fragment> <path> <create|modify|remove> <executable|plain|cleared>`:
/// one file the release changes.
pub fn release_file(file: &ReviewedFile) -> String {
    let fields = [
        file_source(&file.file),
        file_path(&file.file),
        file.change().name(),
        FileMode::of(file).word(),
    ];
    record("release-file", &fields)
}

/// `released <template> <version> <commit>`: the release stored, and the commit its tag marks.
pub fn released(planned: &NewRelease, stored: &Release) -> String {
    let version = stored.version.to_string();
    let fields = [planned.template.as_str(), &version, &stored.commit];
    record("released", &fields)
}

/// Which of the template's files it is: its `template.toml`, or a fragment file.
fn file_source(file: &TemplateFile) -> &'static str {
    match file {
        TemplateFile::Manifest => "template",
        TemplateFile::Fragment(_) => "fragment",
    }
}

/// `template.toml`, or the fragment file's path relative to `local/fragments/`.
pub fn file_path(file: &TemplateFile) -> &str {
    match file {
        TemplateFile::Manifest => "template.toml",
        TemplateFile::Fragment(path) => path,
    }
}

/// The executable mark of a file the release changes. A mark that changes alone leaves the
/// content's diff empty, so it is a state of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Plain,
    Executable,
    /// Released without the mark the latest version's file has.
    Cleared,
}

impl FileMode {
    /// The released file's mark; a removed file's, as the latest version has it.
    pub fn of(file: &ReviewedFile) -> Self {
        let before = file.before.as_ref().is_some_and(|state| state.executable);
        match &file.after {
            Some(after) if after.executable => Self::Executable,
            Some(_) if before => Self::Cleared,
            Some(_) => Self::Plain,
            None if before => Self::Executable,
            None => Self::Plain,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Executable => "executable",
            Self::Cleared => "cleared",
        }
    }
}

#[cfg(test)]
mod tests;
