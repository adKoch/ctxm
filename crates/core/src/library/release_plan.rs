//! Planning a release of a template (REQ-010 §2.2, §2.3, A1.1, A1.5): the version the owner
//! names, the template's `template.toml` as released, and the review of what changed since its
//! latest version, or the whole template for a first release. The plan has an identifier bound
//! to the library's state. The core writes nothing: `ReleaseWriter::store_release` stores the
//! plan's `release()`. The page: `wiki/pages/core/library/versions/releasing/README.md`.

mod changed;
mod error;
mod identity;
mod link_text;
mod linked_versions;
mod links_refused;
mod marks;
mod plan;
mod review;
mod template_files;
mod version_check;

pub(crate) use changed::{changed_since, only_links_moved};
pub use error::ReleasePlanError;
pub use plan::{CodeMark, FileState, ReleaseChange, ReleasePlan, ReviewedFile, TemplateFile};

use super::error::LibraryError;
use super::flatten::flatten;
use super::handle::Library;
use super::overlay::TemplateOverlay;
use super::releases::{Releases, TemplateName};
use super::version::Version;
use review::ReleasedTemplate;

/// What to release, as an entry point is given it: the template's name, the version the owner
/// names, both as written, and the library's identifier the entry point read the library at.
#[derive(Debug, Clone, Copy)]
pub struct ReleaseRequest<'a> {
    pub template: &'a str,
    pub version: &'a str,
    pub read_at: &'a str,
}

/// Plans the release, or says why there is none: a malformed version or name, no such local
/// template, a version the template has or one that reads as it, a link without a version to a
/// template never released, a released template that does not flatten, or nothing changed since
/// the latest version.
pub fn plan_release(
    library: Library<'_>,
    request: &ReleaseRequest,
) -> Result<ReleasePlan, ReleasePlanError> {
    let version = Version::parse(request.version)?;
    let template = TemplateName::parse(request.template)?;
    let written = template_files::read_manifest(library.store, &template)?;
    let releases = Releases::of_template(library.releases, &template)?;
    version_check::check_new_version(&template, &version, &releases)?;
    let manifest = linked_versions::released_manifest(library, &template, &written)?;
    check_flattens(library, &template, &manifest)?;
    let since = releases.latest().cloned();
    let released = ReleasedTemplate {
        name: template,
        manifest,
    };
    let review = marks::marked_review_since(library, &released, since.as_ref())?;
    review::check_changed(&released.name, since.as_ref(), &review)?;
    let release = released.at(version, request.read_at);
    Ok(ReleasePlan::new(release, since, review))
}

/// The library as it is now with the template's `template.toml` as released: flattening the
/// template there checks the release as every later read of it will (entries, fragments, links
/// and their versions, cycles). Refuses with flattening's own refusal.
fn check_flattens(
    library: Library<'_>,
    template: &TemplateName,
    manifest: &str,
) -> Result<(), LibraryError> {
    let released = TemplateOverlay::new(library.store, template.as_str(), manifest.to_string());
    flatten(library.over(&released), template.as_str()).map(|_| ())
}
