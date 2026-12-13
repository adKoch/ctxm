//! The history of a project: what was applied and which files are managed (ADR-004).

use std::collections::BTreeMap;

use super::instance::{resolve_instance_index, AmbiguousInstance, TemplateInstance};
use super::pin::TemplatePin;
use crate::MergeType;

/// A template instance applied to the project, with its pin (a released version and the commit its
/// release named, or a library commit; lock format 8), ordered presets, and instance-scoped
/// variable values (lock format 9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedTemplate {
    pub name: String,
    pub source: String,
    pub pin: TemplatePin,
    /// Ordered preset names applied to this instance (lock format 9); empty for a plain instance.
    pub presets: Vec<String>,
    /// Instance-scoped variable values (lock format 9); win over project-wide `History::values`.
    pub values: BTreeMap<String, String>,
}

impl AppliedTemplate {
    /// A plain template instance with no presets and no instance-scoped values.
    pub fn plain(name: String, source: String, pin: TemplatePin) -> Self {
        Self {
            name,
            source,
            pin,
            presets: Vec::new(),
            values: BTreeMap::new(),
        }
    }

    /// The structured `(template, presets)` identity of this applied instance.
    pub fn instance(&self) -> TemplateInstance {
        TemplateInstance::new(&self.name, self.presets.clone())
    }

    /// Canonical display and lock label: `name` when plain, `name(p1,p2)` with presets.
    pub fn label(&self) -> String {
        self.instance().label()
    }

    /// Whether this applied instance has the exact `(template, presets)` identity `target`.
    pub fn matches_instance(&self, target: &TemplateInstance) -> bool {
        self.name == target.template && self.presets == target.presets
    }
}

/// A file ctxm manages. Its `base` and `rendered` copies are stored beside the lock; `has_base`
/// is false when the apply created the file, so unapply removes it instead of restoring it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedFile {
    /// Canonical path relative to the project (`check_relative`), never inside `.ctxm/`.
    pub path: String,
    /// The templates the file belongs to, in the order they were applied (lock format 5,
    /// ADR-022 §3). Never empty, each one of the history's templates; one from an older lock.
    pub templates: Vec<String>,
    pub merge_type: MergeType,
    /// Set from the library model's executable flag (TSK-025); the file is written with it.
    pub executable: bool,
    pub has_base: bool,
    /// The executable flag of the file before the first apply, which an unapply restores.
    /// `None` when there is no base, or the lock predates the record (versions 1 and 2).
    pub base_executable: Option<bool>,
    /// An update left conflict markers in the file, or changed a file the user had deleted;
    /// `resolve` clears it (ADR-004: conflicts are reported, never resolved silently).
    pub conflicted: bool,
}

/// Everything the lock holds. The saved form keeps templates in the order they were added and
/// lists files and folders sorted.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct History {
    /// In the order they were added, never sorted: the order the whole is flattened in
    /// (REQ-009 §2.1, ADR-022 §1).
    pub templates: Vec<AppliedTemplate>,
    /// The project's variable values (ADR-007: they win over template defaults).
    pub values: BTreeMap<String, String>,
    /// The templates' variable defaults the own layer's parts were last rendered with (lock
    /// format 7; `own_layer_defaults`): an unapply that leaves no template renders those parts
    /// with them, without the library. Empty without a rendered own part, and from an older lock.
    pub defaults: BTreeMap<String, String>,
    pub files: Vec<ManagedFile>,
    /// The project folders an apply or update created for its files (lock format version 4). An
    /// unapply removes each once no managed file is left in it, and only when it is empty, so a
    /// folder the user had, or filled since, stays (DEF-002). Empty from an older lock.
    pub folders: Vec<String>,
}

impl History {
    /// The same history in the order the lock keeps it: files and folders sorted, templates left
    /// in the order they were added.
    pub fn sorted(mut self) -> Self {
        self.files.sort_by(|a, b| a.path.cmp(&b.path));
        self.folders.sort();
        self.folders.dedup();
        self
    }

    pub fn file(&self, path: &str) -> Option<&ManagedFile> {
        self.files.iter().find(|file| file.path == path)
    }

    /// Resolves `target` against the project's applied instances (`resolve_instance_index`).
    pub fn resolve_instance(
        &self,
        target: &TemplateInstance,
    ) -> Result<Option<&AppliedTemplate>, AmbiguousInstance> {
        let instances: Vec<TemplateInstance> = self
            .templates
            .iter()
            .map(AppliedTemplate::instance)
            .collect();
        resolve_instance_index(&instances, target).map(|index| index.map(|i| &self.templates[i]))
    }
}

impl ManagedFile {
    /// Whether `template` is one of the templates the file belongs to.
    pub fn belongs_to(&self, template: &str) -> bool {
        self.templates.iter().any(|name| name == template)
    }

    /// The template the file was first applied with: while a project has one template (until
    /// TSK-153), the only one.
    pub fn first_template(&self) -> &str {
        self.templates.first().map_or("", String::as_str)
    }
}
