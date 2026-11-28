//! The clash warning as one line, its names escaped (ADR-008).

use std::fmt;

use super::{Clash, Remedy};
use crate::library::layer::LayerPin;
use crate::library::paths::escaped;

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
    /// A pin as the warning names it: `coding@2.0`, `coding` at a commit, or `coding` read
    /// without a version. A version and a commit id need no escaping (grammar, hex).
    fn shown(&self, pin: &LayerPin) -> String {
        let template = escaped(&self.template);
        match pin {
            LayerPin::Version(release) => format!("`{template}@{}`", release.version),
            LayerPin::Commit(commit) => format!("`{template}` at commit `{commit}`"),
            LayerPin::Now => format!("`{template}` without a version"),
        }
    }
}

fn remedied(remedy: &Remedy) -> String {
    format!(
        "`{}` links `{}` only and would remove the clash",
        escaped(&remedy.release.to_string()),
        escaped(&remedy.links.to_string())
    )
}
