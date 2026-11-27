//! The review of a release: the template's files as released, compared with its files at the
//! latest version (REQ-010 §2.2), and the refusal of a release that changes none (§3, A1.5).

use super::template_files::{files_of, TemplateFiles};
use super::{ReleasePlanError, ReviewedFile};
use crate::library::handle::Library;
use crate::library::releases::{open_release, NewRelease, Release, TemplateName};
use crate::library::version::Version;
use crate::library::LibraryError;

/// A template as it would be released: its name and the text of its released `template.toml`.
pub(super) struct ReleasedTemplate {
    pub name: TemplateName,
    pub manifest: String,
}

impl ReleasedTemplate {
    /// What `ReleaseWriter::store_release` is given: this template at `version`, planned over
    /// the library at `read_at`.
    pub fn at(self, version: Version, read_at: &str) -> NewRelease {
        NewRelease {
            template: self.name,
            version,
            manifest: self.manifest,
            read_at: read_at.to_string(),
        }
    }
}

/// The files that differ between the template at `since` and the template as `released` over
/// the library as it is now; every file of the template when `since` is `None`.
pub(super) fn review_since(
    library: Library<'_>,
    released: &ReleasedTemplate,
    since: Option<&Release>,
) -> Result<Vec<ReviewedFile>, LibraryError> {
    let template = &released.name;
    let after = files_of(library.store, template, &released.manifest)?;
    let before = match since {
        Some(latest) => files_at(library, template, latest)?,
        None => TemplateFiles::new(),
    };
    Ok(compare(before, after))
}

/// A release that would change no file of the template is refused, naming the latest version.
pub(super) fn check_changed(
    template: &TemplateName,
    since: Option<&Release>,
    review: &[ReviewedFile],
) -> Result<(), ReleasePlanError> {
    match since {
        Some(latest) if review.is_empty() => Err(ReleasePlanError::NothingChanged {
            template: template.to_string(),
            latest: latest.version.clone(),
        }),
        _ => Ok(()),
    }
}

/// The template's files as the library was at the release; none when it held no such template.
fn files_at(
    library: Library<'_>,
    template: &TemplateName,
    release: &Release,
) -> Result<TemplateFiles, LibraryError> {
    let reference = template.at(release.version.clone());
    let content = open_release(library.releases, &reference, release)?;
    match content.read_template(template.as_str())? {
        Some(manifest) => files_of(content.as_ref(), template, &manifest),
        None => Ok(TemplateFiles::new()),
    }
}

/// Every file in either, in `TemplateFile` order, but those equal in both.
fn compare(mut before: TemplateFiles, after: TemplateFiles) -> Vec<ReviewedFile> {
    let mut review = Vec::new();
    for (file, released) in after {
        let earlier = before.remove(&file);
        if earlier.as_ref() != Some(&released) {
            review.push(ReviewedFile {
                file,
                before: earlier,
                after: Some(released),
                marks: Vec::new(),
            });
        }
    }
    let removed = before.into_iter().map(|(file, earlier)| ReviewedFile {
        file,
        before: Some(earlier),
        after: None,
        marks: Vec::new(),
    });
    review.extend(removed);
    review.sort_by(|one, other| one.file.cmp(&other.file));
    review
}
