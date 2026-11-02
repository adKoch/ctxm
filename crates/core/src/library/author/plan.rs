//! The result of planning an authored template: everything the writer has to store, nothing yet
//! stored.

use crate::apply::CodeRisk;
use crate::library::{Item, NewFragment};

/// Whether the plan makes a new template or changes a local one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorKind {
    New,
    Edit,
}

/// A template written in ctxm, checked and ready to be stored as one library change (ADR-019 §2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorPlan {
    pub template: String,
    pub kind: AuthorKind,
    /// The template's `template.toml` after the save.
    pub manifest: String,
    /// Whether `manifest` is written: always for a new template, even an empty one whose text
    /// is `""` like the stored text it starts from; for an edit, when it differs from it.
    pub manifest_changed: bool,
    /// Fragment files to create or change, at paths relative to `local/fragments/`. A file whose
    /// bytes and mode stay the same is not listed (ADR-019 §3).
    pub writes: Vec<NewFragment>,
    /// Fragment files to remove: own fragments (under `<template>/`) no entry uses any more and no
    /// other template uses, sorted.
    pub removals: Vec<String>,
    /// The entries as stored, in order, each with its code marks.
    pub entries: Vec<PlannedEntry>,
    /// The commit message.
    pub message: String,
}

/// One entry of the planned template and why the files it writes into a project can run code
/// (ADR-008 §2), as an apply marks them; empty for a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEntry {
    pub item: Item,
    pub risks: Vec<CodeRisk>,
}

impl AuthorPlan {
    /// An edit that gives back the template as it is stores nothing; a new template never does.
    pub fn changes_nothing(&self) -> bool {
        !self.manifest_changed && self.writes.is_empty() && self.removals.is_empty()
    }

    /// How many entries can run code: what a front end counts before the save.
    pub fn code_running_entries(&self) -> usize {
        let marked = |entry: &&PlannedEntry| !entry.risks.is_empty();
        self.entries.iter().filter(marked).count()
    }
}

pub(super) fn message_for(kind: AuthorKind, template: &str) -> String {
    match kind {
        AuthorKind::New => format!("Create template {template}"),
        AuthorKind::Edit => format!("Change template {template}"),
    }
}
