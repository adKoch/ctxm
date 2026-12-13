//! Why an unapply cannot be planned. Nothing is planned after an error.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::apply::ApplyError;
use crate::history::{AmbiguousInstance, HistoryError, PinError, ProjectError};
use crate::library::escaped;
use crate::rendering::RenderError;

#[derive(Debug, PartialEq, Eq)]
pub enum UnapplyError {
    /// The project has no history of the template.
    NotApplied(String),
    /// A bare template name matched no plain instance while preset instances exist.
    Ambiguous(AmbiguousInstance),
    /// The project has no history: there is no template to take out.
    NothingApplied,
    /// The history lists no such file.
    NotManaged(String),
    /// An update left the file conflicted: the user settles it and runs `ctxm resolve` first.
    Conflicted(String),
    /// The original of a file was asked for, but the apply created the file: it has none.
    NoOriginal(String),
    /// A file of the project could not be read (a symlink, a folder ...).
    Project(ProjectError),
    /// The history is broken (a missing stored copy ...) or refused the result.
    History(HistoryError),
    /// A template left after one is taken out is pinned to a version whose release no longer
    /// names the commit the project recorded (REQ-010 §3): nothing is read at it.
    Pin(PinError),
    /// Planning the templates left after one is taken out failed as an update can (reading the
    /// library, rendering, combining).
    Plan(ApplyError),
    /// An own part could not be rendered when no template is left. The lock may keep no default
    /// for a variable the part reads (one from before format 7 keeps none), which a plan with
    /// the library records: the message says so, naming the variables nothing fills.
    OwnPartUnrendered(ApplyError),
    /// Taking `template` out leaves a variable a part reads with no value: no template left
    /// declares it and the project sets none, so only the template's default filled it. The
    /// message names the variables and how to keep a value for them, with the default each had.
    DefaultLeaves {
        template: String,
        /// The default the template gave each variable nothing fills now (none that it had no
        /// default for), by name: the value that keeps the text as rendered.
        defaults: BTreeMap<String, String>,
        /// Boxed, as the error beside the name would make every `UnapplyError` larger.
        error: Box<ApplyError>,
    },
}

impl fmt::Display for UnapplyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotApplied(template) => write!(
                formatter,
                "template `{}` is not applied to this project",
                escaped(template)
            ),
            Self::Ambiguous(error) => error.fmt(formatter),
            Self::NothingApplied => formatter.write_str("no template is applied to this project"),
            Self::NotManaged(path) => write!(
                formatter,
                "`{}` is not a file ctxm manages; `ctxm status` lists them",
                escaped(path)
            ),
            Self::Conflicted(path) => write!(
                formatter,
                "`{0}` still has conflicts from an update; settle them and run `ctxm resolve {0}` first",
                escaped(path)
            ),
            Self::NoOriginal(path) => write!(
                formatter,
                "`{0}` has no original to take back: ctxm created it; `ctxm unapply {0}` removes \
                 it if you did not edit it",
                escaped(path)
            ),
            Self::Project(error) => error.fmt(formatter),
            Self::History(error) => error.fmt(formatter),
            Self::Pin(error) => error.fmt(formatter),
            Self::Plan(error) => error.fmt(formatter),
            Self::OwnPartUnrendered(error) => {
                write!(formatter, "{error}\n  {}", own_part_advice(error))
            }
            Self::DefaultLeaves {
                template,
                defaults,
                error,
            } => {
                let advice = default_leaving_advice(template, defaults, error);
                write!(formatter, "{error}\n  {advice}")
            }
        }
    }
}

/// What to do when an own part cannot be rendered once no template is left: an update re-plans
/// the project with the library and records the defaults the part reads, or names what is
/// wrong with the part. The update needs the project's templates in the library, so the advice
/// says where to get them back when they are gone from it.
fn own_part_advice(error: &ApplyError) -> String {
    let reads = match unfilled_variables(error).as_slice() {
        [] => "may read a template default this lock does not keep".to_string(),
        names => format!(
            "reads {}, which this lock keeps no default for",
            listed(names)
        ),
    };
    format!(
        "the project's own part {reads} (a lock written before ctxm 0.8 keeps none): run `ctxm \
         update` first, then unapply again; the update needs the project's templates in the \
         library (`ctxm status` names them and their commit): bring back any the library no \
         longer holds, or point ctxm at the library that does (`ctxm config library <path>`, or \
         `CTXM_LIBRARY`, which wins while it is set)"
    )
}

/// How to keep a value the leaving template's default gave: a value set on a draft is kept in
/// the lock once the draft is applied, so the parts left render as before, with the default the
/// text was rendered with.
fn default_leaving_advice(
    template: &str,
    defaults: &BTreeMap<String, String>,
    error: &ApplyError,
) -> String {
    format!(
        "once template `{}` is out, nothing fills {} (only its default did): set a value on a \
         draft first (`ctxm draft set-var <name>=<value>`, then `ctxm apply`), then unapply \
         again{}",
        escaped(template),
        listed(&unfilled_variables(error)),
        kept_as_rendered(defaults)
    )
}

/// The values that keep the text as rendered, or nothing when the template gave none.
fn kept_as_rendered(defaults: &BTreeMap<String, String>) -> String {
    if defaults.is_empty() {
        return String::new();
    }
    let given = defaults
        .iter()
        .map(|(name, value)| format!("`{}` = `{}`", escaped(name), escaped(value)));
    format!(
        "; the text stays as rendered with {}",
        given.collect::<Vec<_>>().join(", ")
    )
}

/// The variables nothing filled, over every fragment that failed to render, sorted, each once.
pub(super) fn unfilled_variables(error: &ApplyError) -> Vec<String> {
    let ApplyError::Render(errors) = error else {
        return Vec::new();
    };
    let names: BTreeSet<&String> = errors.iter().flat_map(RenderError::unfilled).collect();
    names.into_iter().cloned().collect()
}

fn listed(names: &[String]) -> String {
    let quoted = names.iter().map(|name| format!("`{}`", escaped(name)));
    quoted.collect::<Vec<_>>().join(", ")
}

impl std::error::Error for UnapplyError {}

impl From<ProjectError> for UnapplyError {
    fn from(error: ProjectError) -> Self {
        Self::Project(error)
    }
}

impl From<HistoryError> for UnapplyError {
    fn from(error: HistoryError) -> Self {
        Self::History(error)
    }
}
