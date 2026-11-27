//! A version pin against the library's releases now: its release must still name the commit the
//! project recorded, as a released version never changes (REQ-010 §3). The versions port lists a
//! release at the commit its tag names now (`ReleaseStore::list_releases`), so a moved or deleted
//! tag is caught here, against the project's record, and never followed.

use std::fmt;

use super::TemplatePin;
use crate::history::model::AppliedTemplate;
use crate::library::{escaped, LibraryError, ReleaseStore, Releases, TemplateName, Version};

/// Why a version pin is not read: its release no longer names the commit the project recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinError {
    /// The release names another commit now (`named`): its tag was moved.
    Moved { pin: RecordedPin, named: String },
    /// The library has no release of the version any more: its tag was deleted.
    Gone(RecordedPin),
    /// The template's releases could not be read.
    Library(LibraryError),
}

/// A version pin as the project recorded it, named in a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedPin {
    pub template: String,
    pub version: Version,
    pub commit: String,
}

/// Checks every version pin of `templates`, in their order, against the release of its version;
/// the first whose release no longer names the recorded commit is refused. A commit pin names
/// no release, so it is not looked up. Nothing is opened or written.
pub fn check_version_pins(
    releases: &dyn ReleaseStore,
    templates: &[AppliedTemplate],
) -> Result<(), PinError> {
    for template in templates {
        if let TemplatePin::Version { version, commit } = &template.pin {
            let recorded = RecordedPin {
                template: template.name.clone(),
                version: version.clone(),
                commit: commit.clone(),
            };
            check_release(releases, recorded)?;
        }
    }
    Ok(())
}

/// A commit id is compared in either case, as the port takes it.
fn check_release(releases: &dyn ReleaseStore, pin: RecordedPin) -> Result<(), PinError> {
    let template = TemplateName::parse(&pin.template).map_err(PinError::Library)?;
    let listed = Releases::of_template(releases, &template)
        .map_err(|error| PinError::Library(LibraryError::Store(error)))?;
    match listed.find(&pin.version) {
        Some(release) if release.commit.eq_ignore_ascii_case(&pin.commit) => Ok(()),
        Some(release) => Err(PinError::Moved {
            named: release.commit.clone(),
            pin,
        }),
        None => Err(PinError::Gone(pin)),
    }
}

impl RecordedPin {
    /// `template `coding` is pinned to version 2.0 at commit `…``.
    fn described(&self) -> String {
        format!(
            "template `{}` is pinned to version {} at commit `{}`",
            escaped(&self.template),
            self.version,
            escaped(&self.commit)
        )
    }

    /// The release's tag, `<template>@<version>`, escaped.
    fn tag(&self) -> String {
        escaped(&format!("{}@{}", self.template, self.version))
    }
}

impl fmt::Display for PinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Moved { pin, named } => write!(
                formatter,
                "{}, but its release names commit `{}` now: a released version never changes. \
                 Put the tag `{}` back on commit `{}`",
                pin.described(),
                escaped(named),
                pin.tag(),
                escaped(&pin.commit)
            ),
            Self::Gone(pin) => write!(
                formatter,
                "{}, but the library has no release of it any more: a released version never \
                 changes. Tag commit `{}` as `{}` again",
                pin.described(),
                escaped(&pin.commit),
                pin.tag()
            ),
            Self::Library(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for PinError {}
