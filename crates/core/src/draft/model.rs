//! What a draft holds.

use std::collections::BTreeMap;

use super::error::DraftError;
use crate::history::TemplatePin;
use crate::MergeType;

/// A project's setup before it is applied: templates in the order they were added, which is the
/// order they are flattened in (REQ-009 §2.1), and the project's own fragments on top (§2.5).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Draft {
    pub templates: Vec<String>,
    /// The pin each template is planned and applied at (REQ-010 D8), by template name, chosen
    /// with `choose_pin`. A template without one is planned at the commit the library is opened
    /// at, as a draft was before pins, and the draft says so when the library moved
    /// (`DraftPreview::changed_templates`). A pin of a template not in `templates` counts for
    /// nothing: it is neither planned, checked nor stored, so taking a template out needs no
    /// second edit.
    pub pins: BTreeMap<String, TemplatePin>,
    /// The project's variable values (ADR-007: they win over template defaults).
    pub values: BTreeMap<String, String>,
    /// The library commit the draft was made at; a later commit is reported for the templates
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
    /// Adds `template` at the end of the templates, held at `pin`; refused, the draft as it was,
    /// when the draft lists it already.
    pub fn add_template(&mut self, template: String, pin: TemplatePin) -> Result<(), DraftError> {
        if self.lists_template(&template) {
            return Err(DraftError::AlreadyListed(template));
        }
        self.pins.insert(template.clone(), pin);
        self.templates.push(template);
        Ok(())
    }

    /// Whether the draft lists `template`.
    pub fn lists_template(&self, template: &str) -> bool {
        self.templates.iter().any(|name| name == template)
    }

    /// Takes `template` out of the templates with its pin; refused, the draft as it was, when
    /// the draft does not list it.
    pub fn remove_template(&mut self, template: &str) -> Result<(), DraftError> {
        if !self.lists_template(template) {
            return Err(DraftError::NotListed(template.to_string()));
        }
        self.templates.retain(|name| name != template);
        self.pins.remove(template);
        Ok(())
    }

    /// The templates without a pin, which follow the library the draft is planned at.
    pub fn unpinned(&self) -> impl Iterator<Item = &String> {
        self.templates
            .iter()
            .filter(|name| !self.pins.contains_key(*name))
    }

    /// The pins of the templates the draft lists; any other pin counts for nothing.
    pub fn listed_pins(&self) -> impl Iterator<Item = (&String, &TemplatePin)> {
        let pins = self.pins.iter();
        pins.filter(|(name, _)| self.templates.contains(name))
    }
}
