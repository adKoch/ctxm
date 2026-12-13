//! Per-instance flattening, preset resolution, 5-layer rendering, and shared-target
//! deduplication (REQ-014 §2–3). Used by both first-apply and whole-project planning so every
//! command applies the exact same instance semantics.

use std::collections::{BTreeMap, HashMap};
use std::slice;

use crate::history::AppliedTemplate;
use crate::library::{flatten_listed, Library, LibraryError, Listed, Manifest, PresetScope};
use crate::rendering::{ProjectBuiltins, RenderContext, VariableLayers};

use super::error::ApplyError;
use super::format::default_merge_type;
use super::fragments::{self, RenderedFragment};

/// Inputs for flattening and rendering one applied template instance.
pub(crate) struct InstanceRender<'a> {
    pub listed: &'a Listed,
    pub instance: &'a AppliedTemplate,
    pub project_values: &'a BTreeMap<String, String>,
    pub project: &'a ProjectBuiltins,
}

/// The rendered fragments of one instance and its flattened template variable defaults.
pub(crate) struct InstanceOutput {
    pub fragments: Vec<RenderedFragment>,
    pub template_variables: BTreeMap<String, String>,
}

/// Flattens, resolves presets for, and renders one `(template, presets)` instance with its own
/// walk and 5-layer `RenderContext` (`template defaults` < `instance presets` < `project values`
/// < `instance values` < `project built-ins`).
pub(crate) fn render_instance(
    library: Library<'_>,
    input: &InstanceRender<'_>,
) -> Result<InstanceOutput, ApplyError> {
    let flattened = flatten_listed(library, slice::from_ref(input.listed))?;
    let preset_values = resolve_presets(library, input.listed, &input.instance.presets)?;
    let context = RenderContext::from_layers(
        VariableLayers {
            template_defaults: Some(&flattened.variables),
            preset_values: preset_values.as_ref(),
            project_values: Some(input.project_values),
            instance_values: Some(&input.instance.values),
        },
        Some(input.project),
    );
    let entries = fragments::render_targets(&flattened.entries, &context)?;
    let fragments = fragments::read(library, &entries)?;
    let rendered = tag_fragments(fragments::render(fragments, &context)?, input.instance);
    Ok(InstanceOutput {
        fragments: rendered,
        template_variables: flattened.variables,
    })
}

/// Resolves `presets` for `listed` at its pinned commit (`ReadFrom`). Returns `None` when
/// `presets` is empty.
pub(crate) fn resolve_presets(
    library: Library<'_>,
    listed: &Listed,
    presets: &[String],
) -> Result<Option<BTreeMap<String, String>>, ApplyError> {
    if presets.is_empty() {
        return Ok(None);
    }
    let content = listed.from.open(library)?;
    let text = content
        .store()
        .read_template(&listed.name)?
        .ok_or_else(|| LibraryError::UnknownTemplate {
            template: listed.name.clone(),
            linked_from: None,
        })?;
    let manifest = Manifest::parse(&listed.name, &text)?;
    let scope = PresetScope::of_manifest(library, &manifest, &listed.from);
    Ok(Some(scope.resolve(presets)?))
}

/// Deduplicates identical `(target, effective_merge_type, rendered_bytes)` emitted by different
/// instances, keeping the first write and preserving `executable` if either sets it. Own-layer
/// fragments are never deduplicated.
pub(crate) fn deduplicate_shared(fragments: Vec<RenderedFragment>) -> Vec<RenderedFragment> {
    type DedupKey = (String, Option<&'static str>, Vec<u8>);
    let mut seen: HashMap<DedupKey, (String, usize)> = HashMap::new();
    let mut kept: Vec<RenderedFragment> = Vec::with_capacity(fragments.len());
    for part in fragments {
        if part.fragment.entry.is_own() {
            kept.push(part);
            continue;
        }
        let key = dedup_key(&part);
        if let Some((first_owner, kept_index)) = seen.get(&key) {
            if first_owner != &part.owner {
                kept[*kept_index].fragment.executable |= part.fragment.executable;
                continue;
            }
        } else {
            seen.insert(key, (part.owner.clone(), kept.len()));
        }
        kept.push(part);
    }
    kept
}

fn dedup_key(part: &RenderedFragment) -> (String, Option<&'static str>, Vec<u8>) {
    let target = part.fragment.entry.target.clone();
    let merge_type = part
        .fragment
        .entry
        .merge_type
        .or_else(|| default_merge_type(&target))
        .map(|kind| kind.name());
    (target, merge_type, part.rendered.clone())
}

fn tag_fragments(
    mut rendered: Vec<RenderedFragment>,
    instance: &AppliedTemplate,
) -> Vec<RenderedFragment> {
    let owner = instance.label();
    let has_presets = !instance.presets.is_empty();
    for part in &mut rendered {
        part.owner = owner.clone();
        if has_presets {
            part.mark = owner.clone();
        }
    }
    rendered
}
