//! The clash warning (REQ-010 §2.4a, d, g, k): where two layers of one template, at two pins,
//! write the same entry (fragment and target), the later layer's entry is used, as flattening
//! settles it; the warning names the entry, both pins, and a newer release of the template that
//! links the older version and would leave only the newer layer. It is a result beside the
//! flattening, never a change to it. The page:
//! `wiki/pages/core/library/versions/two-versions/README.md`.

mod find;
mod groups;
mod instances;
mod message;
mod plan;
mod remedy;

pub(crate) use groups::group_clashes;
pub use groups::{ClashEntry, ClashGroup};
pub(crate) use instances::{clashes_of_instances, ClashContext, ClashInstance};
pub use plan::PlanClashes;
pub(crate) use plan::{clashes_of_plan, PlanClashRequest};

use super::error::LibraryError;
use super::flatten::{listed_now, walk_listed, Listed};
use super::handle::Library;
use super::layer::LayerPin;
use super::version::TemplateReference;

/// Two pins of one template writing one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clash {
    pub template: String,
    pub fragment: String,
    pub target: String,
    /// The pin whose entry the flattening uses: the layer later in link order.
    pub used: LayerPin,
    /// The other pin writing the entry, whose entry is not used.
    pub replaced: LayerPin,
    /// `None` when no release removes the clash, or the two pins are not both versions.
    pub removed_by: Option<Remedy>,
}

/// A newer release of the template whose link names the older of two versions (`python@1.1`),
/// linking the template only at the newer one (`coding@3.0`): read in its place, nothing reads the
/// older version, so the two layers are one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remedy {
    pub release: TemplateReference,
    pub links: TemplateReference,
}

/// Every clash flattening `templates` meets, as `flatten_list` flattens them, in the order of the
/// entries it gives, each pin replaced in the order the layers were read. A refusal is
/// `flatten_list`'s; a store that cannot list or open a release while a remedy is looked for
/// is an error.
pub fn clashes(library: Library<'_>, templates: &[String]) -> Result<Vec<Clash>, LibraryError> {
    clashes_listed(library, &listed_now(templates))
}

/// The clashes of `templates` each read from its own state of the library, as `flatten_listed`
/// flattens them: the warning for a project that pinned its templates.
pub fn clashes_listed(
    library: Library<'_>,
    templates: &[Listed],
) -> Result<Vec<Clash>, LibraryError> {
    let walked = walk_listed(library, templates)?;
    let found = find::clashing(&walked.flattened.entries, &walked.layers);
    let request = remedy::Request { library, templates };
    let mut remedies = remedy::Remedies::new(request);
    found
        .into_iter()
        .map(|pair| remedies.clash_of(pair))
        .collect()
}
