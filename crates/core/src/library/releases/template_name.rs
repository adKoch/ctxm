//! A template's name on its own, checked: what a release is stored for.

use std::fmt;

use crate::library::error::LibraryError;
use crate::library::paths::check_relative;
use crate::library::version::{TemplateReference, Version};

/// The name of a template, checked by `check_relative` and read as a whole: `team@2.0` is the
/// template `team@2.0`, never `team` at 2.0 (`TemplateReference` reads it so). Only `parse` and
/// `of_reference` make one, so a store given a `TemplateName` is never given an unchecked name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateName(String);

impl TemplateName {
    /// Reads a name as written; a refusal names it as `TemplateReference::parse` does.
    pub fn parse(text: &str) -> Result<Self, LibraryError> {
        match check_relative(text) {
            Ok(()) => Ok(Self(text.to_string())),
            Err(problem) => Err(LibraryError::InvalidName {
                name: text.to_string(),
                version: None,
                problem,
            }),
        }
    }

    /// The name a reference holds, which the reference checked as `parse` checks.
    pub fn of_reference(reference: &TemplateReference) -> Self {
        Self(reference.name().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The template at one of its versions: printed, the name of that release.
    pub fn at(&self, version: Version) -> TemplateReference {
        TemplateReference::at(&self.0, version).expect("a template name is checked as `at` checks")
    }
}

impl fmt::Display for TemplateName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
