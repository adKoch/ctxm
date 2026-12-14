//! Instance- and rendered-target-aware version-clash detection (REQ-014): each template instance
//! walks its own links and renders format-2 target paths with its own presets and values so two
//! instances at different pins only clash on targets that actually collide after rendering.

use std::collections::BTreeMap;
use std::slice;

use super::{find, remedy, Clash};
use crate::library::error::LibraryError;
use crate::library::flatten::{walk_listed, Listed};
use crate::library::flattened::{settle, Candidate, FlatEntry};
use crate::library::handle::Library;
use crate::library::layer::Layer;
use crate::library::manifest::Manifest;
use crate::library::presets::{PresetError, PresetScope};
use crate::rendering::{ProjectBuiltins, RenderContext, Renderer, VariableLayers};

/// One template instance to check for version clashes, with the presets and values that determine
/// its rendered target paths.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ClashInstance<'a> {
    pub listed: &'a Listed,
    pub presets: &'a [String],
    pub values: &'a BTreeMap<String, String>,
}

/// The project-wide rendering inputs shared by every instance when checking clashes.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ClashContext<'a> {
    pub project_values: Option<&'a BTreeMap<String, String>>,
    pub project: Option<&'a ProjectBuiltins>,
}

/// The clashes of `instances`, comparing each instance's rendered target paths. Two pins of one
/// template only clash on an entry when both write the same rendered target path.
pub(crate) fn clashes_of_instances(
    library: Library<'_>,
    instances: &[ClashInstance<'_>],
    context: ClashContext<'_>,
) -> Result<Vec<Clash>, LibraryError> {
    if instances.is_empty() {
        return Ok(Vec::new());
    }
    let walker = InstanceWalker {
        library,
        renderer: Renderer::new(),
        context,
    };
    let (settled, layers) = walker.walk_all(instances)?;
    let found = find::clashing(&settled, &layers);
    let templates: Vec<Listed> = instances.iter().map(|item| item.listed.clone()).collect();
    let mut remedies = remedy::Remedies::new(remedy::Request {
        library,
        templates: &templates,
    });
    found
        .into_iter()
        .map(|pair| remedies.clash_of(pair))
        .collect()
}

struct InstanceWalker<'a> {
    library: Library<'a>,
    renderer: Renderer,
    context: ClashContext<'a>,
}

impl InstanceWalker<'_> {
    fn walk_all(
        &self,
        instances: &[ClashInstance<'_>],
    ) -> Result<(Vec<FlatEntry>, Vec<Layer>), LibraryError> {
        let mut candidates = Vec::new();
        let mut layers = Vec::new();
        for instance in instances {
            let (entries, walked_layers) = self.walk_one(instance)?;
            candidates.extend(entries.into_iter().map(Candidate::linked));
            merge_layers(&mut layers, walked_layers);
        }
        Ok((settle(candidates), layers))
    }

    fn walk_one(
        &self,
        instance: &ClashInstance<'_>,
    ) -> Result<(Vec<FlatEntry>, Vec<Layer>), LibraryError> {
        let walked = walk_listed(self.library, slice::from_ref(instance.listed))?;
        let preset_values = resolve_presets(self.library, instance.listed, instance.presets)?;
        let render_context = self.render_context(
            &walked.flattened.variables,
            preset_values.as_ref(),
            instance.values,
        );
        let entries = walked
            .flattened
            .entries
            .into_iter()
            .map(|entry| self.render_entry_target(entry, &render_context))
            .collect();
        let mut layers = walked.layers;
        for layer in &mut layers {
            self.render_layer_writes(layer, &render_context);
        }
        Ok((entries, layers))
    }

    fn render_context(
        &self,
        template_defaults: &BTreeMap<String, String>,
        preset_values: Option<&BTreeMap<String, String>>,
        instance_values: &BTreeMap<String, String>,
    ) -> RenderContext {
        RenderContext::from_layers(
            VariableLayers {
                template_defaults: Some(template_defaults),
                preset_values,
                project_values: self.context.project_values,
                instance_values: Some(instance_values),
            },
            self.context.project,
        )
    }

    fn render_entry_target(&self, mut entry: FlatEntry, context: &RenderContext) -> FlatEntry {
        if entry.renders_target() {
            if let Ok(rendered) = self.renderer.render_target(&entry, context) {
                entry.target = rendered;
            }
        }
        entry
    }

    fn render_layer_writes(&self, layer: &mut Layer, context: &RenderContext) {
        if !layer.format.renders_targets() {
            return;
        }
        layer.writes = layer
            .writes
            .drain()
            .map(|(fragment, target)| {
                let rendered = self
                    .renderer
                    .render_target_expression(&fragment, &target, context)
                    .unwrap_or(target);
                (fragment, rendered)
            })
            .collect();
    }
}

fn resolve_presets(
    library: Library<'_>,
    listed: &Listed,
    presets: &[String],
) -> Result<Option<BTreeMap<String, String>>, LibraryError> {
    if presets.is_empty() {
        return Ok(None);
    }
    let content = listed.from.open(library)?;
    let Some(text) = content.store().read_template(&listed.name)? else {
        return Ok(None);
    };
    let manifest = Manifest::parse(&listed.name, &text)?;
    let scope = PresetScope::of_manifest(library, &manifest, &listed.from);
    match scope.resolve(presets) {
        Ok(values) => Ok(Some(values)),
        Err(PresetError::Store(error)) => Err(LibraryError::Store(error)),
        Err(_) => Ok(None),
    }
}

fn merge_layers(into: &mut Vec<Layer>, incoming: Vec<Layer>) {
    for layer in incoming {
        let key = layer.key();
        match into.iter_mut().find(|existing| existing.key() == key) {
            Some(existing) => existing.merge_from(layer),
            None => into.push(layer),
        }
    }
}
