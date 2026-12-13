//! Checks one entry of a template against the library before anything is written (ADR-008, ADR-011).

use super::error::{EntryProblem, LibraryError};
use super::flattened::FlatEntry;
use super::manifest::{FragmentItem, TemplateFormat};
use super::paths::check_relative;
use super::reading::Reading;
use super::version::{RefusedName, TemplateReference};

/// Checks the entries of one template, read at `reading`; `template` names it in every error.
pub(crate) struct EntryChecker<'a> {
    pub reading: Reading<'a>,
    pub template: &'a str,
    pub format: TemplateFormat,
}

impl EntryChecker<'_> {
    pub fn fragment(&self, entry: &str, item: &FragmentItem) -> Result<FlatEntry, LibraryError> {
        if !self.format.renders_targets() {
            self.check_path(entry, "target", &item.target)?;
        }
        self.check_path(entry, "fragment", &item.fragment)?;
        self.check_fragment_exists(entry, &item.fragment)?;
        Ok(FlatEntry {
            fragment: item.fragment.clone(),
            target: item.target.clone(),
            merge_type: self.parse_merge_type(entry, item)?,
            render: item.render,
            target_format: self.format,
            source: self.template.to_string(),
            read_from: self.reading.from.clone(),
        })
    }

    /// The template a link names, and the version if it names one. Only the name is checked
    /// (`TemplateReference`): `a/@2.0` is refused for `a/`, `a@b/c` is a name.
    pub fn link(&self, entry: &str, text: &str) -> Result<TemplateReference, LibraryError> {
        TemplateReference::read(text).map_err(|refused| self.refuse(entry, link_problem(refused)))
    }

    pub fn duplicate(&self, entry: &str) -> LibraryError {
        self.refuse(entry, EntryProblem::Duplicate)
    }

    fn check_path(&self, entry: &str, field: &'static str, path: &str) -> Result<(), LibraryError> {
        check_relative(path).map_err(|problem| {
            let path = path.to_string();
            self.refuse(
                entry,
                EntryProblem::UnsafePath {
                    field,
                    path,
                    problem,
                },
            )
        })
    }

    fn check_fragment_exists(&self, entry: &str, path: &str) -> Result<(), LibraryError> {
        if self.reading.content.fragment_exists(path)? {
            return Ok(());
        }
        Err(self.refuse(entry, EntryProblem::MissingFragment(path.to_string())))
    }

    fn parse_merge_type(
        &self,
        entry: &str,
        item: &FragmentItem,
    ) -> Result<Option<crate::MergeType>, LibraryError> {
        let Some(name) = &item.merge_type else {
            return Ok(None);
        };
        match name.parse() {
            Ok(merge_type) => Ok(Some(merge_type)),
            Err(_) => Err(self.refuse(entry, EntryProblem::UnknownMergeType(name.clone()))),
        }
    }

    fn refuse(&self, entry: &str, problem: EntryProblem) -> LibraryError {
        LibraryError::InvalidEntry {
            template: self.template.to_string(),
            entry: entry.to_string(),
            problem,
        }
    }
}

/// A link without a version is refused as a path, as before links could name one.
fn link_problem(refused: RefusedName) -> EntryProblem {
    let RefusedName {
        name,
        version,
        problem,
    } = refused;
    match version {
        None => EntryProblem::UnsafePath {
            field: "link",
            path: name,
            problem,
        },
        Some(version) => EntryProblem::UnsafeLinkName {
            name,
            version,
            problem,
        },
    }
}
