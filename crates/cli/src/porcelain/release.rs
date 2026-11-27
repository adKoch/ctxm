//! The records of `template release` (D4): the release planned, one record per file it changes
//! with a `mark` per reason it can run code, and the release stored. The human review
//! (`commands/template/release/review.rs`) names a file and its executable mark through
//! `file_path` and `released_mode` too, so the two cannot disagree.

use ctxm_core::library::{NewRelease, Release, ReleasePlan, ReviewedFile, TemplateFile};

use super::{record, FileMode};

/// `release <template> <version> <since> <identifier> <changes that can run code>`: the release
/// planned; `since` is the latest version before it, empty for a first release.
pub fn release(plan: &ReleasePlan) -> String {
    let planned = plan.release();
    let version = planned.version.to_string();
    let since = plan
        .since()
        .map(|latest| latest.version.to_string())
        .unwrap_or_default();
    let count = plan.code_running_changes().to_string();
    let fields = [
        planned.template.as_str(),
        &version,
        &since,
        plan.id(),
        &count,
    ];
    record("release", &fields)
}

/// `release-file <manifest|fragment> <path> <create|modify|remove> <executable|plain|cleared>`
/// for one file the release changes, then `mark <target> <reason>` per project path and reason
/// it can run code.
pub fn release_file(file: &ReviewedFile) -> Vec<String> {
    let fields = [
        file_source(&file.file),
        file_path(&file.file),
        file.change().name(),
        released_mode(file).word(),
    ];
    let mut records = vec![record("release-file", &fields)];
    let marks = file.marks.iter();
    records.extend(marks.map(|mark| record("mark", &[&mark.target, mark.risk.name()])));
    records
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
        TemplateFile::Manifest => "manifest",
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

/// The released file's executable mark; a removed file's, as the latest version has it.
pub fn released_mode(file: &ReviewedFile) -> FileMode {
    let before = file.before.as_ref().is_some_and(|state| state.executable);
    match &file.after {
        Some(after) => FileMode::of(after.executable, before && !after.executable),
        None => FileMode::of(before, false),
    }
}

#[cfg(test)]
mod tests;
