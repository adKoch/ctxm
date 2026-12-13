//! Why a fragment could not be rendered. Every error names the fragment (ADR-007).

use std::fmt;

use crate::library::escaped;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderError {
    /// The fragment's path in the library.
    pub fragment: String,
    pub problem: RenderProblem,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderProblem {
    /// A fragment marked for rendering must be text.
    NotUtf8,
    /// The template engine refused the text; `line` counts from 1 when the engine knows it.
    Template {
        line: Option<usize>,
        /// The engine's error kind and detail, for example `undefined value`.
        message: String,
        /// For an undefined value: the variables the text reads that nothing fills, sorted, as
        /// the engine does not name them. Empty for any other failure.
        unfilled: Vec<String>,
    },
}

impl RenderError {
    pub(crate) fn not_utf8(fragment: &str) -> Self {
        Self {
            fragment: fragment.to_string(),
            problem: RenderProblem::NotUtf8,
        }
    }

    /// The engine's failure; `unfilled` is kept only when it was an undefined value.
    pub(crate) fn from_engine(
        fragment: &str,
        error: &minijinja::Error,
        unfilled: Vec<String>,
    ) -> Self {
        let detail = error.detail().map(|detail| format!(": {detail}"));
        let undefined = error.kind() == minijinja::ErrorKind::UndefinedError;
        Self {
            fragment: fragment.to_string(),
            problem: RenderProblem::Template {
                line: error.line(),
                message: format!("{}{}", error.kind(), detail.unwrap_or_default()),
                unfilled: if undefined { unfilled } else { Vec::new() },
            },
        }
    }

    /// The variables nothing filled, when the fragment failed on an undefined value.
    pub fn unfilled(&self) -> &[String] {
        match &self.problem {
            RenderProblem::Template { unfilled, .. } => unfilled,
            RenderProblem::NotUtf8 => &[],
        }
    }

    /// Whether the failure was caused by one or more unfilled variables.
    pub fn has_unfilled(&self) -> bool {
        !self.unfilled().is_empty()
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fragment = escaped(&self.fragment);
        match &self.problem {
            RenderProblem::NotUtf8 => write!(
                formatter,
                "fragment `{fragment}` is marked for rendering but is not UTF-8 text"
            ),
            RenderProblem::Template {
                line: Some(line),
                message,
                ..
            } => write!(formatter, "fragment `{fragment}`, line {line}: {message}"),
            RenderProblem::Template {
                line: None,
                message,
                ..
            } => write!(formatter, "fragment `{fragment}`: {message}"),
        }
    }
}

impl std::error::Error for RenderError {}
