//! `<name>` or `<name>@<version>`: how a link, a command-line argument and a git tag name a
//! template (REQ-010 A1.1, decided i). The one place that splits at `@` for a version;
//! `forked-from` keeps its own `<name>@<commit>`.

use std::fmt;

use super::Version;
use crate::library::error::LibraryError;
use crate::library::paths::check_relative;

/// A template named with or without one of its versions.
///
/// A name whose last `@`-part is a version can only be built with a version (`team@2.0@1.1`),
/// since `team@2.0` reads as `team` at 2.0: there is no way to build it without one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateReference {
    name: String,
    version: Option<Version>,
}

impl TemplateReference {
    /// Reads a reference as written. The name is checked as a link's name is; `text` names it
    /// in the error.
    pub fn parse(text: &str) -> Result<Self, LibraryError> {
        let (name, version) = split_at_version(text);
        check_name(name, text)?;
        Ok(Self {
            name: name.to_string(),
            version,
        })
    }

    /// The template at one of its versions. Printed, it is the link a release writes and the
    /// name of the release's git tag.
    pub fn at(name: &str, version: Version) -> Result<Self, LibraryError> {
        check_name(name, name)?;
        Ok(Self {
            name: name.to_string(),
            version: Some(version),
        })
    }

    /// The template's name, checked: what a store is asked for.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The version named, or `None` when the text named the template alone.
    pub fn version(&self) -> Option<&Version> {
        self.version.as_ref()
    }
}

impl fmt::Display for TemplateReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.version {
            Some(version) => write!(formatter, "{}@{version}", self.name),
            None => formatter.write_str(&self.name),
        }
    }
}

/// Only the last `@` can separate a version, and only when a version follows it: a name may
/// hold `@`, a version never does. Any other text is a name as a whole, so `team@core` names
/// the template `team@core`, and a mistyped version reads as a template that does not exist.
fn split_at_version(text: &str) -> (&str, Option<Version>) {
    let Some((name, last_part)) = text.rsplit_once('@') else {
        return (text, None);
    };
    match Version::parse(last_part) {
        Ok(version) => (name, Some(version)),
        Err(_) => (text, None),
    }
}

fn check_name(name: &str, written: &str) -> Result<(), LibraryError> {
    check_relative(name).map_err(|problem| LibraryError::InvalidName {
        name: written.to_string(),
        problem,
    })
}
