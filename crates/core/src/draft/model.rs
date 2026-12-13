//! What a draft holds.

use std::collections::BTreeMap;

use super::error::DraftError;
use crate::history::{resolve_instance_index, AmbiguousInstance, TemplateInstance, TemplatePin};
use crate::library::problem_with;
use crate::MergeType;

/// One template instance in a draft: its name, ordered presets, optional pin, and instance-scoped
/// variable values (draft format 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftInstance {
    pub name: String,
    /// Ordered preset names; empty for a plain instance.
    pub presets: Vec<String>,
    /// The pin this instance is planned and applied at (`choose_pin`); `None` follows the library
    /// commit the draft is planned at.
    pub pin: Option<TemplatePin>,
    /// Instance-scoped variable values; win over project-wide `Draft::values`.
    pub values: BTreeMap<String, String>,
}

impl DraftInstance {
    /// A plain instance with no presets and no instance-scoped values.
    pub fn plain(name: impl Into<String>, pin: Option<TemplatePin>) -> Self {
        Self {
            name: name.into(),
            presets: Vec::new(),
            pin,
            values: BTreeMap::new(),
        }
    }

    /// An instance with the given template name, ordered presets, and optional pin.
    pub fn with_presets(
        name: impl Into<String>,
        presets: Vec<String>,
        pin: Option<TemplatePin>,
    ) -> Self {
        Self {
            name: name.into(),
            presets,
            pin,
            values: BTreeMap::new(),
        }
    }

    /// The structured `(template, presets)` identity of this drafted instance.
    pub fn instance(&self) -> TemplateInstance {
        TemplateInstance::new(&self.name, self.presets.clone())
    }

    /// Canonical display label: `name` when plain, `name(p1,p2)` with presets.
    pub fn label(&self) -> String {
        self.instance().label()
    }

    /// Whether this drafted instance has the exact `(template, presets)` identity `target`.
    pub fn matches_instance(&self, target: &TemplateInstance) -> bool {
        self.name == target.template && self.presets == target.presets
    }
}

/// A project's setup before it is applied: template instances in the order they were added, which
/// is the order they are planned in (REQ-009 §2.1, REQ-014 §3), and the project's own fragments
/// on top (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Draft {
    pub instances: Vec<DraftInstance>,
    /// The project's variable values (ADR-007: they win over template defaults and presets).
    pub values: BTreeMap<String, String>,
    /// The library commit the draft was made at; a later commit is reported for the instances
    /// without a pin (REQ-009 §2a.2).
    pub commit: String,
    /// The project's own layer, one fragment per target, in the order they were added.
    pub own: Vec<OwnFragment>,
}

/// One file or section of the project's own layer (REQ-009 §2a.7), set like a template entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnFragment {
    /// Canonical project path (`check_relative`), never inside `.ctxm/`.
    pub target: String,
    /// `None` takes the format's default, as a template entry without one does.
    pub merge_type: Option<MergeType>,
    /// Whether the content's variables are filled before it is merged (ADR-007).
    pub render: bool,
    pub content: Vec<u8>,
}

impl Draft {
    /// Adds plain `template` at the end, held at `pin`; refused when already listed.
    pub fn add_template(&mut self, template: String, pin: TemplatePin) -> Result<(), DraftError> {
        self.add_instance(TemplateInstance::plain(template), Some(pin))
    }

    /// Adds `instance` at the end, held at `pin`; refused when `(template, presets)` is already
    /// listed.
    pub fn add_instance(
        &mut self,
        instance: TemplateInstance,
        pin: Option<TemplatePin>,
    ) -> Result<(), DraftError> {
        if self.lists_instance(&instance) {
            return Err(DraftError::AlreadyListed(instance.label()));
        }
        let drafted = DraftInstance::with_presets(instance.template, instance.presets, pin);
        self.instances.push(drafted);
        Ok(())
    }

    /// Whether the draft lists the plain instance of `template`.
    pub fn lists_template(&self, template: &str) -> bool {
        self.lists_instance(&TemplateInstance::plain(template))
    }

    /// Whether the draft lists the exact `(template, presets)` instance.
    pub fn lists_instance(&self, instance: &TemplateInstance) -> bool {
        self.instances
            .iter()
            .any(|item| item.matches_instance(instance))
    }

    /// Takes plain `template` out of the draft; refuses with `Ambiguous` when only preset
    /// instances of `template` are listed, or `NotListed` when none is.
    pub fn remove_template(&mut self, template: &str) -> Result<(), DraftError> {
        self.remove_instance(&TemplateInstance::plain(template))
    }

    /// Takes `target` out of the draft; resolves bare names via `resolve_instance_index`.
    pub fn remove_instance(&mut self, target: &TemplateInstance) -> Result<(), DraftError> {
        let index = self.locate(target)?;
        self.instances.remove(index);
        Ok(())
    }

    /// Sets a project-wide variable (`target = None`) or an instance-scoped variable
    /// (`target = Some(instance)`), refusing invalid variable names or unknown/ambiguous targets.
    pub fn set_var(
        &mut self,
        target: Option<&TemplateInstance>,
        name: String,
        value: String,
    ) -> Result<(), DraftError> {
        if let Some(problem) = problem_with(&name) {
            return Err(DraftError::InvalidValue { name, problem });
        }
        match target {
            None => {
                self.values.insert(name, value);
            }
            Some(instance) => {
                let index = self.locate(instance)?;
                self.instances[index].values.insert(name, value);
            }
        }
        Ok(())
    }

    /// Removes a project-wide variable (`target = None`) or an instance-scoped variable
    /// (`target = Some(instance)`). Returns whether the variable was set.
    pub fn remove_var(
        &mut self,
        target: Option<&TemplateInstance>,
        name: &str,
    ) -> Result<bool, DraftError> {
        let removed = match target {
            None => self.values.remove(name).is_some(),
            Some(instance) => {
                let index = self.locate(instance)?;
                self.instances[index].values.remove(name).is_some()
            }
        };
        Ok(removed)
    }

    /// Canonical labels of all listed instances in project order.
    pub fn template_labels(&self) -> Vec<String> {
        self.instances.iter().map(DraftInstance::label).collect()
    }

    /// Canonical labels of instances without a pin, which follow the library the draft is planned at.
    pub fn unpinned(&self) -> impl Iterator<Item = String> + '_ {
        self.instances
            .iter()
            .filter(|instance| instance.pin.is_none())
            .map(DraftInstance::label)
    }

    /// Resolves `target` against the draft's instances (`resolve_instance_index`).
    pub fn resolve_instance(
        &self,
        target: &TemplateInstance,
    ) -> Result<Option<&DraftInstance>, AmbiguousInstance> {
        let keys: Vec<TemplateInstance> =
            self.instances.iter().map(DraftInstance::instance).collect();
        resolve_instance_index(&keys, target).map(|index| index.map(|i| &self.instances[i]))
    }

    fn locate(&self, target: &TemplateInstance) -> Result<usize, DraftError> {
        let keys: Vec<TemplateInstance> =
            self.instances.iter().map(DraftInstance::instance).collect();
        match resolve_instance_index(&keys, target) {
            Ok(Some(index)) => Ok(index),
            Ok(None) => Err(DraftError::NotListed(target.label())),
            Err(ambiguous) => Err(DraftError::Ambiguous(ambiguous)),
        }
    }
}
