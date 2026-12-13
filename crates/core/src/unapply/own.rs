//! The project's own layer when an unapply leaves no template (REQ-009 §2a.8, TSK-169): its parts
//! stay in the files as plain text and the layer leaves `.ctxm/` with the lock. A file the layer
//! writes is given back onto its original with the own part combined on it, so the restore takes
//! only the templates' parts out. The library is not read: an own fragment is rendered with the
//! templates' defaults the lock kept for it (`History::defaults`, REQ-011 §3), the project's
//! values and the built-ins, so it stays as the last plan rendered it. A lock from before format 7
//! kept no defaults: a part reading one is refused as a render is, until a plan records them.

use crate::apply::fragments::{self, Fragment, RenderedFragment};
use crate::apply::targets;
use crate::draft::OwnFragment;
use crate::history::{
    compose_own_layer, own_layer_content_path, read_own_layer, FileChange, History, ManagedFile,
    ProjectFile, ProjectFiles,
};
use crate::library::{FlatEntry, ReadFrom, OWN_LAYER};
use crate::rendering::{ProjectBuiltins, RenderContext};

use super::error::UnapplyError;

/// The own layer as an unapply that leaves no template sees it; empty otherwise, or when the
/// project has none.
pub(super) struct OwnParts {
    layer: Vec<OwnFragment>,
    rendered: Vec<RenderedFragment>,
}

impl OwnParts {
    /// No own part outlives an unapply that leaves a template: such a plan never reads the layer.
    pub fn none() -> Self {
        Self {
            layer: Vec::new(),
            rendered: Vec::new(),
        }
    }

    /// The project's own layer, read and rendered as the last plan rendered it: with the
    /// defaults the history kept, under the project's values.
    pub fn read(
        project: &dyn ProjectFiles,
        history: &History,
        builtins: &ProjectBuiltins,
    ) -> Result<Self, UnapplyError> {
        let layer = read_own_layer(project, history)?;
        let context = RenderContext::new(&history.defaults, &history.values, builtins);
        let unrendered = layer.iter().map(fragment_of).collect();
        let rendered =
            fragments::render(unrendered, &context).map_err(UnapplyError::OwnPartUnrendered)?;
        Ok(Self { layer, rendered })
    }

    /// The original of `managed` with its own part combined on it, as plain text; `None` when the
    /// layer does not write the file.
    pub fn plain(
        &self,
        managed: &ManagedFile,
        original: Option<ProjectFile>,
    ) -> Result<Option<Vec<u8>>, UnapplyError> {
        let own = self
            .rendered
            .iter()
            .filter(|r| r.fragment.entry.target == managed.path);
        let own: Vec<RenderedFragment> = own.cloned().collect();
        if own.is_empty() || !managed.belongs_to(OWN_LAYER) {
            return Ok(None);
        }
        let combined = targets::combine(&|_| Ok(original.clone()), &own);
        let target = combined.map_err(UnapplyError::Plan)?.pop();
        Ok(target.map(|target| target.content))
    }

    /// What leaves `.ctxm/` with the layer: every part but those of the `held` files, which stay
    /// managed with theirs for a later unapply. No change for a project without a layer, so a
    /// 0.6 plan's text stays as it was (its identifier does not: `identity.rs`).
    pub fn leaving(
        &self,
        project: &dyn ProjectFiles,
        held: &[&str],
    ) -> Result<Vec<FileChange>, UnapplyError> {
        if self.layer.is_empty() {
            return Ok(Vec::new());
        }
        let still_held = |fragment: &&OwnFragment| held.contains(&fragment.target.as_str());
        let kept: Vec<OwnFragment> = self.layer.iter().filter(still_held).cloned().collect();
        Ok(compose_own_layer(project, &kept)?)
    }
}

/// An own fragment never runs code (`update::whole`'s `read_fragments`).
fn fragment_of(own: &OwnFragment) -> Fragment {
    let entry = FlatEntry {
        fragment: own_layer_content_path(&own.target),
        target: own.target.clone(),
        merge_type: own.merge_type,
        render: own.render,
        target_format: crate::library::TemplateFormat::V1,
        source: OWN_LAYER.to_string(),
        read_from: ReadFrom::Now,
    };
    Fragment {
        entry,
        bytes: own.content.clone(),
        executable: false,
    }
}
