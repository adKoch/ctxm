//! Templates with releases (REQ-010): one call writes a template as of one state, commits it
//! and, for a release, tags the commit (`release_tags`). A template here is one fragment written
//! to `<name>.md` whose text names the state, so whatever reads it shows which state it read.
//! `versions_listed` reads the releases back as every list shows them.

use ctxm_core::library::{Releases, TemplateReference};

use crate::library_repo::LibraryRepo;
use crate::release_tags::{release, ReleaseTag};

/// A release made in one call: the template as of `version`, its commit and its tag.
pub struct TemplateRelease<'a> {
    pub template: &'a str,
    pub version: &'a str,
    /// Seconds since the Unix epoch: a greater one is a newer release.
    pub released_at: i64,
}

/// The releases of REQ-010's acceptance "versions are ordered by number, then by release time",
/// in the order they were made: 2.1-a first, 2.1-b next, 2.0 last.
pub const CODING_AS_ACCEPTED: [TemplateRelease<'static>; 3] = [
    coding("2.1-a", 100),
    coding("2.1-b", 200),
    coding("2.0", 300),
];

/// The order every list shows them in; the first is the latest.
pub const CODING_ORDER_ACCEPTED: [&str; 3] = ["2.1-b", "2.1-a", "2.0"];

/// The accepted releases with the times of 2.1-a and 2.1-b exchanged: the newer release is on
/// the older commit, was tagged first and has the earlier text. Only the release time gives
/// `CODING_ORDER_BY_TIME_ALONE`; the accepted scenario also comes out right by commit order.
pub const CODING_TIMES_AGAINST_COMMITS: [TemplateRelease<'static>; 3] = [
    coding("2.1-a", 200),
    coding("2.1-b", 100),
    coding("2.0", 300),
];

pub const CODING_ORDER_BY_TIME_ALONE: [&str; 3] = ["2.1-a", "2.1-b", "2.0"];

const fn coding(version: &'static str, released_at: i64) -> TemplateRelease<'static> {
    TemplateRelease {
        template: "coding",
        version,
        released_at,
    }
}

/// Makes each release in turn, every one on a commit of its own; returns the commit ids in the
/// same order.
pub fn release_each(library: &LibraryRepo, releases: &[TemplateRelease]) -> Vec<String> {
    releases
        .iter()
        .map(|next| release_template(library, next))
        .collect()
}

/// Commits the template as of `made.version` and tags that commit as the release; returns the
/// commit id.
pub fn release_template(library: &LibraryRepo, made: &TemplateRelease) -> String {
    let commit = commit_template(library, made.template, made.version);
    let tag = ReleaseTag::on(&commit, made.template, made.version).at(made.released_at);
    release(library, &tag);
    commit
}

/// A new library holding `coding`, released as 2.0 at time 100 at its only commit; returns that
/// commit too.
pub fn coding_released() -> (LibraryRepo, String) {
    let library = LibraryRepo::init();
    let commit = release_template(&library, &coding("2.0", 100));
    (library, commit)
}

/// Writes template `name` as of `state` and commits the library; returns the commit id. Called
/// alone it is unreleased work: `commit_template(&library, "coding", "work after 2.0")`.
pub fn commit_template(library: &LibraryRepo, name: &str, state: &str) -> String {
    library.write(&manifest_path(name), manifest_of(name).as_bytes());
    let fragment = format!("local/fragments/{name}/notes.md");
    library.write(&fragment, text_of(name, state).as_bytes());
    library.commit_all(&format!("{name} as of {state}"))
}

/// Where the library keeps a template's `template.toml`, as a repository path.
pub fn manifest_path(template: &str) -> String {
    format!("local/templates/{template}/template.toml")
}

/// The file template `name` writes into a project.
pub fn target_of(name: &str) -> String {
    format!("{name}.md")
}

/// What that file holds when the template is read as of `state`: a version, or the words
/// `commit_template` was given.
pub fn text_of(name: &str, state: &str) -> String {
    format!("## {name}\n\nAs of {state}.\n")
}

fn manifest_of(name: &str) -> String {
    let target = target_of(name);
    format!("[[entry]]\nfragment = \"{name}/notes.md\"\ntarget = \"{target}\"\n")
}

/// The template's versions as the core lists them through the git adapter, the latest first.
/// `template` is a name alone: a name ending in a version reads as that version of a shorter
/// name, so ask the adapter itself (`list_releases`) for such a template.
pub fn versions_listed(library: &LibraryRepo, template: &str) -> Vec<String> {
    let named = TemplateReference::parse(template).expect("a template name");
    assert_eq!(named.version(), None, "{template} names a version");
    let releases = Releases::read(&library.open(), &named)
        .unwrap_or_else(|error| panic!("{template}: {error}"));
    releases
        .latest_first()
        .iter()
        .map(|release| release.version.to_string())
        .collect()
}
