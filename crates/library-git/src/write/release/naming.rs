//! The name of a release's tag, `<template>@<version>`, checked against what git can hold before
//! anything is written. Git refuses some names outright, and cannot keep a tag beside a folder
//! of tags of the same name: `team@2.0` and `team@2.0/more@1.0` as files would need one path to
//! be both. Every tag counts, the packed ones and the files git cannot read too (`loose.rs`).

use std::fs;

use ctxm_core::library::{NameRefusal, NewRelease, ReleaseError, WriteError};
use git2::{ErrorCode, Repository, Tag};

use super::super::failed;
use crate::placement::folders_of;
use crate::releases::{release_named, tag_files, TAGS};

const TAG_PREFIX: &str = "refs/tags/";

/// The name of the release's tag, once git can hold it as a new tag: refused are a name git's
/// rules for a tag refuse, a version the template has, and a name beside another tag.
pub(super) fn new_tag_name(
    repository: &Repository,
    release: &NewRelease,
) -> Result<String, ReleaseError> {
    let name = release.template.at(release.version.clone()).to_string();
    if !Tag::is_valid_name(&name) {
        return Err(unusable(release, NameRefusal::ReferenceRules));
    }
    if tag_exists(repository, &name)? {
        return Err(ReleaseError::AlreadyReleased {
            template: release.template.to_string(),
            version: release.version.clone(),
        });
    }
    match tag_beside(repository, &name)? {
        Some(other) => Err(beside(release, &other)),
        None => Ok(name),
    }
}

fn unusable(release: &NewRelease, reason: NameRefusal) -> ReleaseError {
    ReleaseError::UnusableName {
        template: release.template.to_string(),
        version: release.version.clone(),
        reason: Box::new(reason),
    }
}

/// Whether the library keeps a tag of this name: a file of its own, a file git cannot read, or
/// a line of `packed-refs`.
fn tag_exists(repository: &Repository, name: &str) -> Result<bool, WriteError> {
    let reference = format!("{TAG_PREFIX}{name}");
    let file = fs::symlink_metadata(repository.commondir().join(&reference));
    if file.is_ok_and(|found| !found.is_dir()) {
        return Ok(true);
    }
    match repository.find_reference(&reference) {
        Ok(_) => Ok(true),
        Err(error) if error.code() == ErrorCode::NotFound => Ok(false),
        Err(error) => Err(failed(error)),
    }
}

/// The first tag, by name, whose name is a folder of `name` or has `name` as a folder.
fn tag_beside(repository: &Repository, name: &str) -> Result<Option<String>, WriteError> {
    for folder in folders_of(name) {
        if tag_exists(repository, folder)? {
            return Ok(Some(folder.to_string()));
        }
    }
    let mut below = tags_below(repository, name)?;
    below.sort();
    Ok(below.into_iter().next())
}

/// The names of the tags in the folder `name`, at any depth; a name that is not UTF-8 shows
/// its bytes as U+FFFD.
fn tags_below(repository: &Repository, name: &str) -> Result<Vec<String>, WriteError> {
    let folder = format!("{TAG_PREFIX}{name}/");
    let listed = repository
        .references_glob(&format!("{folder}*"))
        .map_err(failed)?;
    let mut names = Vec::new();
    for reference in listed {
        let reference = reference.map_err(failed)?;
        names.push(String::from_utf8_lossy(reference.name_bytes()).into_owned());
    }
    let files =
        tag_files(repository).map_err(|error| WriteError::Failed(format!("{TAGS}: {error}")))?;
    names.extend(files.into_iter().filter(|file| file.starts_with(&folder)));
    let tag_names = names
        .iter()
        .filter_map(|name| name.strip_prefix(TAG_PREFIX));
    Ok(tag_names.map(str::to_string).collect())
}

/// The refusal names what the name sits beside: a release (`releases::release_named`), or a tag
/// that is no release (a name outside the grammar, or one git refuses).
fn beside(release: &NewRelease, other: &str) -> ReleaseError {
    let reason = match release_named(other) {
        Some(named) => NameRefusal::BesideRelease {
            template: named.template,
            version: named.version,
        },
        None => NameRefusal::BesideTag {
            tag: other.to_string(),
        },
    };
    unusable(release, reason)
}
