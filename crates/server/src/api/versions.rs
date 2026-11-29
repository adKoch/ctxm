//! A template's versions (REQ-010 §2.7, A1.2): `listTemplateVersions` lists its releases the
//! latest first, as `ctxm show <template>` does, and `TemplateAt` is the query of every read that
//! takes a version (`getTemplate`, `previewTemplate`). The version is outside input: the core's
//! grammar checks it before the library is asked. A read at a version is read-only: the template
//! editor's read and writes take no version, so only the template as the library holds it now is
//! ever edited (`wiki/pages/server/template-versions/README.md`).

use axum::extract::State;
use axum::response::Response;
use ctxm_core::library::{
    open_release, LibraryError, LibraryStore, Release, Releases, TemplateName as CheckedName,
    TemplateReference, Version,
};
use ctxm_library_git::GitLibrary;
use serde::{Deserialize, Serialize};

use super::library::{open_library, TemplateName};
use super::request::Params;
use super::template::{check_name, read_text};
use super::text::Label;
use super::{blocking, ok, refusal, ApiError};
use crate::state::AppState;

/// `?name=[&version=]`: a template's raw name and, for a read at one of its releases, the
/// version. Any other parameter is refused (`bad-request`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateAt {
    pub name: String,
    pub version: Option<String>,
}

/// What a read asks for, checked: the template, and the version, `None` for the library as it
/// is now.
pub struct Requested {
    pub name: String,
    pub version: Option<Version>,
}

impl TemplateAt {
    /// The name, then the version, each refused as the contract says (`invalid-name`,
    /// `invalid-version`) before the library is read.
    pub fn checked(self) -> Result<Requested, ApiError> {
        check_name(&self.name)?;
        let version = self.version.as_deref().map(Version::parse).transpose();
        Ok(Requested {
            name: self.name,
            version: version.map_err(refusal::version)?,
        })
    }
}

/// A template at one of its releases, found: the reference as the core prints it
/// (`coding@2.0`) and the release.
pub struct Released {
    pub reference: TemplateReference,
    pub release: Release,
}

impl Released {
    /// The release of `version` of the template; one it has no release of is
    /// `404 version-not-found`, as a link to it from no template is refused.
    pub fn find(library: &GitLibrary, name: &str, version: &Version) -> Result<Self, ApiError> {
        let template = checked_name(name)?;
        let releases = Releases::of_template(library, &template).map_err(refusal::store)?;
        let reference = template.at(version.clone());
        Self::of_read(reference, releases.find(version).cloned())
    }

    /// A release a read reported: none for a reference that names a version is a version the
    /// template has no release of.
    pub fn of_read(
        reference: TemplateReference,
        release: Option<Release>,
    ) -> Result<Self, ApiError> {
        match release {
            Some(release) => Ok(Self { reference, release }),
            None => Err(refusal::library(LibraryError::UnknownVersion {
                reference,
                linked_from: None,
            })),
        }
    }

    /// The library as it was at the release's own commit, so what is read is what `commit`
    /// names, even if the tag moved since `find`.
    pub fn open<'a>(
        &self,
        library: &'a GitLibrary,
    ) -> Result<Box<dyn LibraryStore + 'a>, ApiError> {
        open_release(library, &self.reference, &self.release).map_err(refusal::store)
    }
}

/// The state of the library an answer was read at, which every read that takes a version
/// answers (`commit`, `version`): the commit, and the version released there, `None` for the
/// library as it is now. A write takes `commit` as `readAt` only while the library is still at it.
pub struct ReadAt {
    pub commit: String,
    pub version: Option<String>,
}

impl ReadAt {
    pub fn now(library: &GitLibrary) -> Self {
        Self {
            commit: library.commit(),
            version: None,
        }
    }

    pub fn of(released: &Released) -> Self {
        Self {
            commit: released.release.commit.clone(),
            version: Some(released.release.version.to_string()),
        }
    }
}

#[derive(Serialize)]
struct TemplateVersions {
    template: Label,
    versions: Vec<ReleaseAnswer>,
}

/// A version's text is grammar-checked and a commit is hex, so neither is escaped.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseAnswer {
    version: String,
    commit: String,
    released_at: i64,
}

pub async fn list_template_versions(
    State(state): State<AppState>,
    Params(query): Params<TemplateName>,
) -> Response {
    blocking(move || {
        let library = open_library(&state)?;
        let releases = releases_of(&library, &query.name)?;
        if releases.latest().is_none() {
            refuse_unknown_template(&library, &query.name)?;
        }
        ok(TemplateVersions {
            template: Label::of(&query.name),
            versions: releases.latest_first().iter().map(answer).collect(),
        })
    })
    .await
}

/// The name read as a whole (`team@2.0` is the template `team@2.0`), as `ctxm show` reads it.
fn releases_of(library: &GitLibrary, name: &str) -> Result<Releases, ApiError> {
    let template = checked_name(name)?;
    Releases::of_template(library, &template).map_err(refusal::store)
}

/// The server's one way to a checked template name for a release: the API's name check, then
/// the core's.
pub fn checked_name(name: &str) -> Result<CheckedName, ApiError> {
    check_name(name)?;
    CheckedName::parse(name).map_err(refusal::library)
}

/// A template with no release is still a template: one the library does not hold is
/// `404 template-not-found`.
fn refuse_unknown_template(library: &GitLibrary, name: &str) -> Result<(), ApiError> {
    read_text(library, name).map(drop)
}

fn answer(release: &Release) -> ReleaseAnswer {
    ReleaseAnswer {
        version: release.version.to_string(),
        commit: release.commit.clone(),
        released_at: release.released_at.unix_seconds(),
    }
}
