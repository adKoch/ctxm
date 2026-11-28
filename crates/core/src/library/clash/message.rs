//! The clash warning as one line, its names escaped (ADR-008).

use std::fmt;

use super::{Clash, Remedy};
use crate::library::layer::LayerPin;
use crate::library::paths::escaped;

/// The warning line of a clash, naming `LayerPin::Now` as the commit the caller read the library
/// at, if it read it at one.
pub struct ClashLine<'c> {
    clash: &'c Clash,
    now: Option<&'c str>,
}

impl Clash {
    /// The line for a caller that read the library `Now` at a commit of its own (REQ-010 A1.4):
    /// `Now` is named as that commit, never as "without a version". A plan finds its clashes
    /// with `clashes_of_plan` and status with `listed_at_pins`; both read such a layer as its
    /// commit first, so their clashes never name `Now`.
    pub fn line_at_commit<'c>(&'c self, commit: &'c str) -> ClashLine<'c> {
        ClashLine {
            clash: self,
            now: Some(commit),
        }
    }
}

/// The line for a caller that read the library as it is, unreleased work included: `Now` is
/// named as the template without a version.
impl fmt::Display for Clash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let line = ClashLine {
            clash: self,
            now: None,
        };
        line.fmt(formatter)
    }
}

impl fmt::Display for ClashLine<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clash = self.clash;
        let (replaced, used) = (self.shown(&clash.replaced), self.shown(&clash.used));
        write!(
            formatter,
            "{replaced} and {used} both write `{}` to `{}`; {used}, linked later, is used",
            escaped(&clash.fragment),
            escaped(&clash.target)
        )?;
        match &clash.removed_by {
            Some(remedy) => write!(formatter, "; {}", remedied(remedy)),
            None => Ok(()),
        }
    }
}

impl ClashLine<'_> {
    fn shown(&self, pin: &LayerPin) -> String {
        named(&self.clash.template, pin, self.now)
    }
}

/// A pin as the warning names it: `coding@2.0`, `coding` at a commit, or `coding` read
/// without a version. A commit id comes from the versions port, so it is escaped too.
pub(crate) fn named(template: &str, pin: &LayerPin, now: Option<&str>) -> String {
    let template = escaped(template);
    match (pin, now) {
        (LayerPin::Version(release), _) => format!("`{template}@{}`", release.version),
        (LayerPin::Commit(commit), _) => at_commit(&template, commit),
        (LayerPin::Now, Some(commit)) => at_commit(&template, commit),
        (LayerPin::Now, None) => format!("`{template}` without a version"),
    }
}

fn at_commit(template: &str, commit: &str) -> String {
    format!("`{template}` at commit `{}`", escaped(commit))
}

/// What a remedy says: the release that links the newer version only.
pub(crate) fn remedied(remedy: &Remedy) -> String {
    format!(
        "`{}` links `{}` only and would remove the clash",
        escaped(&remedy.release.to_string()),
        escaped(&remedy.links.to_string())
    )
}
