//! The clash warning as one line, its names escaped (ADR-008).

use std::fmt;

use super::{Clash, Remedy};
use crate::library::layer::LayerPin;
use crate::library::paths::escaped;

/// The warning line of a clash. A plan and the status read a layer held as the library now as
/// its commit before they find clashes (`clashes_of_plan`, `listed_at_pins`), so `Now` here is
/// the template as the library is, without a version.
impl fmt::Display for Clash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (replaced, used) = (self.shown(&self.replaced), self.shown(&self.used));
        write!(
            formatter,
            "{replaced} and {used} both write `{}` to `{}`; {used}, linked later, is used",
            escaped(&self.fragment),
            escaped(&self.target)
        )?;
        match &self.removed_by {
            Some(remedy) => write!(formatter, "; {}", remedied(remedy)),
            None => Ok(()),
        }
    }
}

impl Clash {
    fn shown(&self, pin: &LayerPin) -> String {
        named(&self.template, pin)
    }
}

/// A pin as the warning names it: `coding@2.0`, `coding` at a commit, or `coding` read
/// without a version. A commit id comes from the versions port, so it is escaped too.
pub(crate) fn named(template: &str, pin: &LayerPin) -> String {
    let template = escaped(template);
    match pin {
        LayerPin::Version(release) => format!("`{template}@{}`", release.version),
        LayerPin::Commit(commit) => format!("`{template}` at commit `{}`", escaped(commit)),
        LayerPin::Now => format!("`{template}` without a version"),
    }
}

/// What a remedy says: the release that links the newer version only.
pub(crate) fn remedied(remedy: &Remedy) -> String {
    format!(
        "`{}` links `{}` only and would remove the clash",
        escaped(&remedy.release.to_string()),
        escaped(&remedy.links.to_string())
    )
}
