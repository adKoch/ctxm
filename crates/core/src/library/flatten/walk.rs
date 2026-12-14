//! The walk flattening runs over a template's links: each layer, a template at one pin, entered
//! once (`layer.rs`), a cycle found by name.

mod located;

use std::collections::HashSet;

use super::level::Level;
use super::named::{LayerWrites, Named};
use super::Part;
use crate::library::entry::EntryChecker;
use crate::library::error::LibraryError;
use crate::library::handle::Library;
use crate::library::layer::{EntryKey, Layer, LayerKey, LayerPin, Linker};
use crate::library::manifest::{Item, Manifest};
use crate::library::paths::check_relative;
use crate::library::reading::{open_linked, ReadFrom, Reading};
use crate::library::version::TemplateReference;

pub(crate) use located::Replacement;

pub(super) struct Walk<'a> {
    library: Library<'a>,
    /// Templates being flattened right now, outermost first: a link back into one is a cycle,
    /// at any version, so `coding@2.0` reached from inside `coding@1.0` is one.
    stack: Vec<String>,
    /// Layers already flattened: reached again (a diamond), they add nothing (ADR-003). The same
    /// template at another pin is another layer (REQ-010 §2.4a).
    included: HashSet<LayerKey>,
    /// Every layer flattened, each after the layers it links.
    layers: Vec<Layer>,
    replacement: Option<Replacement>,
}

impl<'a> Walk<'a> {
    pub(super) fn new(library: Library<'a>) -> Self {
        Self {
            library,
            stack: Vec::new(),
            included: HashSet::new(),
            layers: Vec::new(),
            replacement: None,
        }
    }

    /// A walk that reads `replacement.by` in place of its layer where the project can change the
    /// link (`located.rs`).
    pub(super) fn replacing(library: Library<'a>, replacement: Replacement) -> Self {
        Self {
            replacement: Some(replacement),
            ..Self::new(library)
        }
    }

    pub(super) fn into_layers(self) -> Vec<Layer> {
        self.layers
    }

    /// A template named by the caller, not by a link, read from `from` (the library as it is now,
    /// or where a project pinned it): its name is checked as `flatten`'s is. The project can
    /// change the pin of a template it lists, so a remedy's trial reads its release in the
    /// listed layer's place (`located.rs`).
    pub(super) fn include_listed(
        &mut self,
        name: &str,
        from: &ReadFrom,
    ) -> Result<Part, LibraryError> {
        check_relative(name).map_err(|problem| LibraryError::InvalidName {
            name: name.to_string(),
            version: None,
            problem,
        })?;
        match self.replacing_listed(name, from) {
            Some(release) => self.include_reference(&release),
            None => self.include_at(name, from),
        }
    }

    /// A template the caller names, read where the caller listed it.
    fn include_at(&mut self, name: &str, from: &ReadFrom) -> Result<Part, LibraryError> {
        if !self.enters(name, from)? {
            self.record_reach(name, from, None);
            return Ok(Part::default());
        }
        let now = Reading::now(self.library.store);
        let opened = open_linked(self.library, from.clone(), now)?;
        let named = Named {
            name,
            written: name,
            linker: None,
        };
        self.include(named, opened.reading())
    }

    /// A template the caller names with a version, or without one: read as a link from a
    /// template read now would read it.
    pub(super) fn include_reference(
        &mut self,
        reference: &TemplateReference,
    ) -> Result<Part, LibraryError> {
        let now = Reading::now(self.library.store);
        self.include_located(reference, None, now)
    }

    /// A linked template, read where its link says.
    fn include_link(
        &mut self,
        reference: &TemplateReference,
        linked_from: &str,
        linker: Reading<'_>,
    ) -> Result<Part, LibraryError> {
        let linking = Linker {
            template: linked_from.to_string(),
            pin: LayerPin::of(linked_from, linker.from),
        };
        self.include_located(reference, Some(linking), linker)
    }

    /// Whether the walk goes into `name` read at `from`: a link back into a template being
    /// flattened is a cycle; a layer already flattened (a diamond) is not gone into again.
    fn enters(&self, name: &str, from: &ReadFrom) -> Result<bool, LibraryError> {
        if let Some(path) = self.cycle_through(name) {
            return Err(LibraryError::Cycle { path });
        }
        Ok(!self.included.contains(&LayerKey::of(name, from)))
    }

    /// Records who reached a layer already flattened: a diamond adds nothing else.
    fn record_reach(&mut self, name: &str, from: &ReadFrom, by: Option<Linker>) {
        let key = LayerKey::of(name, from);
        if let Some(layer) = self.layers.iter_mut().find(|layer| layer.key() == key) {
            layer.reached_by.again(by);
        }
    }

    /// Flattens the named template read at `reading` and records it as a layer.
    fn include(&mut self, named: Named, reading: Reading<'_>) -> Result<Part, LibraryError> {
        let name = named.name;
        let manifest = named.load(reading)?;
        let format = manifest.format;
        self.stack.push(name.to_string());
        let expanded = self.expand(name, manifest, reading);
        self.stack.pop();
        self.included.insert(LayerKey::of(name, reading.from));
        let (part, entries) = expanded?;
        let writes = LayerWrites { format, entries };
        self.layers.push(named.into_layer(reading.from, writes));
        Ok(part)
    }

    fn cycle_through(&self, name: &str) -> Option<Vec<String>> {
        let start = self.stack.iter().position(|open| open == name)?;
        let mut path = self.stack[start..].to_vec();
        path.push(name.to_string());
        Some(path)
    }

    /// The template's entries settled, and the entries it writes itself.
    fn expand(
        &mut self,
        name: &str,
        manifest: Manifest,
        reading: Reading<'_>,
    ) -> Result<(Part, HashSet<EntryKey>), LibraryError> {
        let mut level = Level::new(EntryChecker {
            reading,
            template: name,
            format: manifest.format,
        });
        for (index, item) in manifest.items.iter().enumerate() {
            self.add_item(&mut level, index + 1, item)?;
        }
        level.variables.extend(manifest.variables);
        Ok(level.settled())
    }

    fn add_item(
        &mut self,
        level: &mut Level,
        number: usize,
        item: &Item,
    ) -> Result<(), LibraryError> {
        let label = item.label(number);
        match item {
            Item::Link(text) => {
                let reference = level.checker.link(&label, text)?;
                let (template, reading) = (level.checker.template, level.checker.reading);
                let linked = self.include_link(&reference, template, reading)?;
                level.add_linked(linked);
                Ok(())
            }
            Item::Fragment(fragment) => level.add_own(&label, fragment),
        }
    }
}
