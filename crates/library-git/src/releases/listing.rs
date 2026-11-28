//! One reading of the repository's tags as releases, for one template or for every template:
//! the tag files git cannot read first (`loose.rs`), then every tag git lists, each read once
//! (`tag.rs`). A caller that asks about many templates asks for every template, and the tags are
//! walked once for all of them.

use ctxm_core::library::{AllReleases, Release, ReleaseTime, StoreError, Version};
use git2::{Reference, Repository};

use super::{loose, release_named, tag, TAGS};
use crate::error::quoted;
use crate::tree::failure;

/// Every tag at any depth, so the release of a nested template (`group/inner@1.0`) is among
/// them. Listed as references: libgit2's lists of tag names lose every tag beside one name it
/// refuses, without an error.
const EVERY_TAG: &str = "refs/tags/*";
const TAG_PREFIX: &str = "refs/tags/";

/// Whose releases a reading is asked for. A tag of another template is left out before it is
/// read, so its damage is no error of this reading.
pub(super) enum Asked<'a> {
    Every,
    Template(&'a str),
}

impl Asked<'_> {
    fn includes(&self, template: &str) -> bool {
        match self {
            Self::Every => true,
            Self::Template(asked) => *asked == template,
        }
    }
}

/// The releases of the templates asked for, each with the commit its tag marks now. A release
/// that cannot be read is its own template's error and no other's; the error returned here is
/// git failing to list the tags at all.
pub(super) fn read(repository: &Repository, asked: Asked<'_>) -> Result<AllReleases, StoreError> {
    let mut reading = Reading {
        repository,
        asked,
        found: AllReleases::default(),
    };
    reading.add_damaged_files()?;
    reading.add_tags()?;
    Ok(reading.found)
}

struct Reading<'a> {
    repository: &'a Repository,
    asked: Asked<'a>,
    found: AllReleases,
}

impl Reading<'_> {
    /// Adds, as its template's error, each release whose tag file git cannot read: the listing
    /// would skip the file and show nothing, or an older packed copy of the tag, in its place.
    fn add_damaged_files(&mut self) -> Result<(), StoreError> {
        let files = loose::tag_files(self.repository)
            .map_err(|error| StoreError(format!("{}: {error}", quoted(TAGS))))?;
        for name in files {
            let Some((template, version)) = self.release_asked(&name) else {
                continue;
            };
            if let Some(problem) = loose::damage(self.repository, &name) {
                let refused = unreadable(&template, &version, problem);
                self.found.add(&template, Err(refused));
            }
        }
        Ok(())
    }

    /// Adds each release git lists, read where its tag is now, or the reason it cannot be read.
    fn add_tags(&mut self) -> Result<(), StoreError> {
        let tags = self.repository.references_glob(EVERY_TAG);
        for tag in tags.map_err(tags_failure)? {
            let tag = tag.map_err(tags_failure)?;
            // A tag whose name is not UTF-8 is no release: no template has such a name.
            let Some(named) = tag.name().and_then(|name| self.release_asked(name)) else {
                continue;
            };
            let read = release_at(self.repository, &tag, &named);
            self.found.add(&named.0, read);
        }
        Ok(())
    }

    /// The template and version the tag with this full reference name releases, when the
    /// template is asked for.
    fn release_asked(&self, reference_name: &str) -> Option<(String, Version)> {
        let named = release_named(reference_name.strip_prefix(TAG_PREFIX)?)?;
        self.asked.includes(&named.0).then_some(named)
    }
}

fn tags_failure(error: git2::Error) -> StoreError {
    failure(TAGS, error)
}

/// The release `named` (a template and a version) with the commit its tag marks now.
fn release_at(
    repository: &Repository,
    tag: &Reference<'_>,
    named: &(String, Version),
) -> Result<Release, StoreError> {
    let (template, version) = named;
    let marked =
        tag::read(repository, tag).map_err(|problem| unreadable(template, version, problem))?;
    Ok(Release {
        version: version.clone(),
        commit: marked.commit.to_string(),
        released_at: ReleaseTime::from_unix_seconds(marked.released_at),
    })
}

/// The template and the version passed the core's checks; they are quoted all the same, like
/// every name in a message. Git's own failure gets no advice about the tag: the fault may lie
/// elsewhere in the repository.
fn unreadable(template: &str, version: &Version, problem: tag::Unreadable) -> StoreError {
    let release = quoted(&format!("{template}@{version}"));
    StoreError(match problem {
        tag::Unreadable::Failed(_) => format!("the release {release} {problem}"),
        problem => format!(
            "the release {release} marks no commit: its tag {problem}; put the tag back on the \
             commit it released, or delete it"
        ),
    })
}
