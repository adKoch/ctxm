//! One file of a draft's preview: its review as an update's (`ReviewedFile`), whether it stays
//! managed, its content, where each line comes from and its difference to the file on disk. A
//! denylisted file is listed, its content, lines and difference withheld.

use ctxm_core::apply::LineMark;
use ctxm_core::draft::PreviewFile;
use ctxm_core::library::OWN_LAYER;
use serde::Serialize;

use super::super::incoming::reviewed::{reviewed, ReviewedFile};
use super::super::text::{Content, Label};
use crate::denylist::is_denied;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewedFile {
    #[serde(flatten)]
    review: ReviewedFile,
    managed: bool,
    content: Option<Content>,
    line_sources: Vec<LineSource>,
    diff: Vec<String>,
}

/// Where one line of the result comes from (REQ-009 §2.4): the own layer has its own word, never
/// a template name, so the UI words it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "origin", rename_all = "kebab-case")]
pub enum LineSource {
    Template { template: Label },
    Own,
    Existing,
}

impl PreviewedFile {
    pub fn of(file: &PreviewFile) -> Self {
        let review = reviewed(&file.file);
        if is_denied(&file.file.path) {
            return Self::withheld(review, file.managed);
        }
        Self {
            review,
            managed: file.managed,
            content: file.file.content.as_deref().map(Content::of),
            line_sources: file.marks.iter().map(LineSource::of).collect(),
            diff: file.diff(),
        }
    }

    fn withheld(review: ReviewedFile, managed: bool) -> Self {
        Self {
            review,
            managed,
            content: None,
            line_sources: Vec::new(),
            diff: Vec::new(),
        }
    }
}

impl LineSource {
    pub fn of(mark: &LineMark) -> Self {
        match mark {
            LineMark::Existing => Self::Existing,
            LineMark::Layer(source) if source == OWN_LAYER => Self::Own,
            LineMark::Layer(source) => Self::Template {
                template: Label::of(source),
            },
        }
    }
}

#[cfg(test)]
mod tests;
