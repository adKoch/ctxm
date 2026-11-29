//! Whether a template differs from its latest version: the question a release plan answers by
//! refusing with `NothingChanged`, asked here without a version to name. And whether the only
//! difference is its links without a version, which would be released at newer versions.

use super::link_text::{write_links, PinnedLink};
use super::linked_versions::{released_manifest, versionless_links};
use super::review::{review_since, ReleasedTemplate};
use super::template_files::read_manifest;
use super::ReleasePlanError;
use crate::library::handle::Library;
use crate::library::manifest::{Item, Manifest};
use crate::library::releases::{open_release, Release, TemplateName};
use crate::library::version::TemplateReference;
use crate::library::LibraryError;

/// Whether releasing the template now would change a file since `latest`: the same review a
/// release plan holds, so "unversioned" and "a release is accepted" never disagree.
///
/// A template whose links cannot be written as versions (a link to a template never released,
/// links the text cannot hold) is compared as written: its release would be refused, and what
/// the owner changed still shows.
pub(crate) fn changed_since(
    library: Library<'_>,
    template: &TemplateName,
    latest: &Release,
) -> Result<bool, LibraryError> {
    let written = read_manifest(library.store, template)?;
    let manifest = released_or_written(library, template, written)?;
    let released = ReleasedTemplate {
        name: template.clone(),
        manifest,
    };
    let review = review_since(library, &released, Some(latest))?;
    Ok(!review.is_empty())
}

/// Whether the template, each link without a version written as the version `latest` links it
/// at, is exactly its files at `latest`: then nothing the owner wrote changed, and only the
/// linked templates' newer versions make it differ. A link `latest` left without a version too
/// is compared as written. `false` when it has no link without a version, or `latest` has no
/// link to the same template at that entry.
pub(crate) fn only_links_moved(
    library: Library<'_>,
    template: &TemplateName,
    latest: &Release,
) -> Result<bool, LibraryError> {
    let Some(as_released) = written_as_released(library, template, latest)? else {
        return Ok(false);
    };
    let released = ReleasedTemplate {
        name: template.clone(),
        manifest: as_released,
    };
    let review = review_since(library, &released, Some(latest))?;
    Ok(review.is_empty())
}

fn released_or_written(
    library: Library<'_>,
    template: &TemplateName,
    written: String,
) -> Result<String, LibraryError> {
    match released_manifest(library, template, &written) {
        Ok(released) => Ok(released),
        Err(ReleasePlanError::UnreleasedLink { .. } | ReleasePlanError::LinksUnwritable { .. }) => {
            Ok(written)
        }
        Err(error) => Err(passed_on(error)),
    }
}

/// A failure other than links that cannot be written, as the status's error. Only `Library`
/// comes from writing the links today; any other ends the status with the plan's own sentence,
/// never read as "compare as written".
fn passed_on(error: ReleasePlanError) -> LibraryError {
    match error {
        ReleasePlanError::Library(error) => error,
        other => LibraryError::ReleasePlanRefused {
            message: other.to_string(),
        },
    }
}

/// The written text with each link without a version written as `latest`'s text links it;
/// `None` when there is no such link, or one is not linked to the same template there.
fn written_as_released(
    library: Library<'_>,
    template: &TemplateName,
    latest: &Release,
) -> Result<Option<String>, LibraryError> {
    let written = read_manifest(library.store, template)?;
    let reference = template.at(latest.version.clone());
    let content = open_release(library.releases, &reference, latest)?;
    let Some(released) = content.read_template(template.as_str())? else {
        return Ok(None);
    };
    let pinned = pins_in(template, &written, &released);
    Ok(pinned.and_then(|pinned| write_links(template, &written, &pinned).ok()))
}

/// How a link without a version in the written text stands against the release.
enum LinkSince {
    /// The release links the same template with a version, which the text would be written with.
    Pinned(PinnedLink),
    /// The release left the same link without a version too: the owner changed nothing there.
    AsWritten,
    /// The release has no such link at that entry, or links another template.
    Changed,
}

/// For each link without a version in `written`, the link with a version to the same template
/// at its entry in `released`; a link the release left without a version stays as written, so
/// the list may be empty. `None` when `written` has no link without a version, or one has no
/// link to the same template there.
fn pins_in(template: &TemplateName, written: &str, released: &str) -> Option<Vec<PinnedLink>> {
    let now = Manifest::parse(template.as_str(), written).ok()?;
    let then = Manifest::parse(template.as_str(), released).ok()?;
    let versionless = versionless_links(&now);
    if versionless.is_empty() {
        return None;
    }
    let mut pinned = Vec::new();
    for (entry, linked) in versionless {
        match link_since(&then, entry, &linked) {
            LinkSince::Pinned(link) => pinned.push(link),
            LinkSince::AsWritten => {}
            LinkSince::Changed => return None,
        }
    }
    Some(pinned)
}

fn link_since(then: &Manifest, entry: usize, linked: &TemplateReference) -> LinkSince {
    let Some(Item::Link(text)) = then.items.get(entry) else {
        return LinkSince::Changed;
    };
    let Ok(held) = TemplateReference::parse(text) else {
        return LinkSince::Changed;
    };
    match (held.name() == linked.name(), held.version()) {
        (false, _) => LinkSince::Changed,
        (true, None) => LinkSince::AsWritten,
        // `PinnedLink::latest` is the version written in; here, the one `released` holds.
        (true, Some(_)) => LinkSince::Pinned(PinnedLink {
            entry,
            latest: held,
        }),
    }
}
