//! How the walk names a template it includes, in what it reads and refuses, and in the layer
//! it records.

use std::collections::HashSet;

use crate::library::error::LibraryError;
use crate::library::layer::{EntryKey, Layer, LayerPin, Linker, Reaches};
use crate::library::manifest::{Manifest, TemplateFormat};
use crate::library::reading::{ReadFrom, Reading};
use crate::library::version::TemplateReference;

/// A template the walk includes: its name, the text that named it (`coding@2.0` for a link at
/// a version), and the template linking it, if any.
pub(super) struct Named<'r> {
    pub name: &'r str,
    pub written: &'r str,
    pub linker: Option<Linker>,
}

/// What a layer writes itself and the manifest format that governs its target paths.
pub(super) struct LayerWrites {
    pub format: TemplateFormat,
    pub entries: HashSet<EntryKey>,
}

impl Named<'_> {
    /// The template's manifest, read where the template is read.
    pub fn load(&self, reading: Reading<'_>) -> Result<Manifest, LibraryError> {
        match reading.content.read_template(self.name)? {
            Some(text) => Manifest::parse(self.name, &text),
            None => Err(LibraryError::UnknownTemplate {
                template: self.written.to_string(),
                linked_from: self.linker.as_ref().map(|linker| linker.template.clone()),
            }),
        }
    }

    /// The layer the template makes, read at `from`, writing `writes` itself.
    pub fn into_layer(self, from: &ReadFrom, writes: LayerWrites) -> Layer {
        Layer {
            template: self.name.to_string(),
            pin: LayerPin::of(self.name, from),
            format: writes.format,
            reached_by: Reaches::first(self.linker),
            writes: writes.entries,
        }
    }
}

/// The refusal of a version its template has no release of, linked from `linker` or named by
/// the caller.
pub(super) fn unknown_version(
    reference: &TemplateReference,
    linker: Option<&Linker>,
) -> LibraryError {
    LibraryError::UnknownVersion {
        reference: reference.clone(),
        linked_from: linker.map(|linker| linker.template.clone()),
    }
}
