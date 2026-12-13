//! Structured `(template, presets)` instance identity, canonical `template(p1,p2)` labels,
//! shorthand parsing (`template(p1,p2)` and `template(p1,p2)@version`), and bare-name resolution
//! (REQ-014 §3).
//! The page: `wiki/pages/core/history/instances.md`.

use std::fmt;

use crate::library::{
    check_relative, escaped, parse_preset_list, PathProblem, PresetError, Version,
};

/// One applied or drafted instance of a template: its template name and its ordered preset list.
/// Order is significant: `agent(a,b)` and `agent(b,a)` are distinct instances.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TemplateInstance {
    pub template: String,
    pub presets: Vec<String>,
}

impl TemplateInstance {
    /// A plain instance with no presets.
    pub fn plain(template: impl Into<String>) -> Self {
        Self {
            template: template.into(),
            presets: Vec::new(),
        }
    }

    /// An instance with the given template name and ordered presets.
    pub fn new(template: impl Into<String>, presets: Vec<String>) -> Self {
        Self {
            template: template.into(),
            presets,
        }
    }

    /// Canonical display and lock label: `template` when plain, `template(p1,p2)` with presets.
    pub fn label(&self) -> String {
        if self.presets.is_empty() {
            return self.template.clone();
        }
        format!("{}({})", self.template, self.presets.join(","))
    }

    /// Whether this instance has no presets.
    pub fn is_plain(&self) -> bool {
        self.presets.is_empty()
    }

    /// Parses `<template>` or `<template>(p1,p2)`, checking the template path and preset list.
    pub fn parse_label(raw: &str) -> Result<Self, InstanceParseError> {
        let (name, presets) = split_shorthand(raw)?;
        check_relative(name).map_err(|problem| InstanceParseError::InvalidTemplate {
            name: name.to_string(),
            problem,
        })?;
        Ok(Self::new(name, presets))
    }
}

impl fmt::Display for TemplateInstance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label())
    }
}

/// An instance reference with an optional `@version` suffix: `template`, `template@1.0`,
/// `template(p1,p2)`, or `template(p1,p2)@1.0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceReference {
    pub instance: TemplateInstance,
    pub version: Option<Version>,
}

impl InstanceReference {
    /// Parses `<template>[(p1,p2)][@<version>]`. Only text after the last `@` that parses as a
    /// `Version` is read as a version, matching `TemplateReference::parse`.
    pub fn parse(raw: &str) -> Result<Self, InstanceParseError> {
        let (base, version) = split_version(raw);
        let instance = TemplateInstance::parse_label(base)?;
        Ok(Self { instance, version })
    }
}

impl fmt::Display for InstanceReference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.version {
            Some(version) => write!(formatter, "{}@{version}", self.instance.label()),
            None => formatter.write_str(&self.instance.label()),
        }
    }
}

/// Why an instance label or shorthand reference cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstanceParseError {
    InvalidTemplate { name: String, problem: PathProblem },
    MalformedShorthand(String),
    Preset(PresetError),
}

impl fmt::Display for InstanceParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTemplate { name, problem } => {
                write!(
                    formatter,
                    "template `{}` is refused: {problem}",
                    escaped(name)
                )
            }
            Self::MalformedShorthand(raw) => write!(
                formatter,
                "malformed preset shorthand in `{}`: expected `<template>(<preset>,...)`",
                escaped(raw)
            ),
            Self::Preset(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for InstanceParseError {}

/// A bare template name matched no plain instance, while one or more preset instances of that
/// template exist (REQ-014 §13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguousInstance {
    pub template: String,
    pub applied: Vec<TemplateInstance>,
}

impl fmt::Display for AmbiguousInstance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let labels: Vec<String> = self
            .applied
            .iter()
            .map(|instance| format!("`{}`", escaped(&instance.label())))
            .collect();
        write!(
            formatter,
            "template `{}` has preset instances applied ({}); select one with `-p`/`--preset`",
            escaped(&self.template),
            labels.join(", ")
        )
    }
}

impl std::error::Error for AmbiguousInstance {}

/// Resolves `target` against `instances`: exact `(template, presets)` match returns `Ok(Some(i))`;
/// a plain target with no plain match returns `Err(AmbiguousInstance)` when preset instances of
/// that template exist, else `Ok(None)`; an explicit-preset target with no exact match returns
/// `Ok(None)`.
pub fn resolve_instance_index(
    instances: &[TemplateInstance],
    target: &TemplateInstance,
) -> Result<Option<usize>, AmbiguousInstance> {
    if let Some(index) = instances.iter().position(|instance| instance == target) {
        return Ok(Some(index));
    }
    if !target.is_plain() {
        return Ok(None);
    }
    let applied: Vec<TemplateInstance> = instances
        .iter()
        .filter(|instance| instance.template == target.template)
        .cloned()
        .collect();
    if applied.is_empty() {
        return Ok(None);
    }
    Err(AmbiguousInstance {
        template: target.template.clone(),
        applied,
    })
}

fn split_version(text: &str) -> (&str, Option<Version>) {
    let Some((base, last)) = text.rsplit_once('@') else {
        return (text, None);
    };
    match Version::parse(last) {
        Ok(version) => (base, Some(version)),
        Err(_) => (text, None),
    }
}

fn split_shorthand(base: &str) -> Result<(&str, Vec<String>), InstanceParseError> {
    if !base.contains(['(', ')']) {
        return Ok((base, Vec::new()));
    }
    let Some((name, rest)) = base.split_once('(') else {
        return Err(InstanceParseError::MalformedShorthand(base.to_string()));
    };
    let Some(inner) = rest.strip_suffix(')') else {
        return Err(InstanceParseError::MalformedShorthand(base.to_string()));
    };
    let presets = parse_preset_list(inner).map_err(InstanceParseError::Preset)?;
    Ok((name, presets))
}
