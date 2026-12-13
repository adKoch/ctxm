//! The walk over a template's links, each read where its link says, noting the first problem.

use std::collections::HashSet;

use super::{Ancestor, AncestorKind, Lineage};
use crate::library::entry::EntryChecker;
use crate::library::error::LibraryError;
use crate::library::layer::LayerKey;
use crate::library::manifest::{Item, Manifest};
use crate::library::reading::{locate_link, open_linked, ReadFrom, Reading};
use crate::library::version::TemplateReference;
use crate::library::{Library, StoreError};

pub(super) struct Walk<'a> {
    library: Library<'a>,
    /// Templates whose links are being walked, the asked one first: a link back to one is a cycle.
    stack: Vec<String>,
    /// Linked templates already listed, and the asked one: each is listed once.
    listed: HashSet<String>,
    /// Layers, templates at one pin, whose links were walked or are being walked: each is walked
    /// once, as flattening enters each once (`layer.rs`), so two versions of one template are
    /// both walked.
    walked: HashSet<LayerKey>,
    lineage: Lineage,
}

/// A link to walk on: the template it names and where that template is read.
struct Onward {
    reference: TemplateReference,
    from: ReadFrom,
}

impl<'a> Walk<'a> {
    /// The templates `template` links, directly first, then those reached through them, with
    /// the first problem met. Its own manifest is read as it is now.
    pub(super) fn links_of(
        library: Library<'a>,
        template: &str,
        manifest: &Manifest,
    ) -> Result<Lineage, StoreError> {
        let mut walk = Self {
            library,
            stack: vec![template.to_string()],
            listed: HashSet::from([template.to_string()]),
            walked: HashSet::new(),
            lineage: Lineage {
                ancestors: Vec::new(),
                problem: None,
            },
        };
        let now = Reading::now(library.store);
        let asked = EntryChecker {
            reading: now,
            template,
            format: manifest.format,
        };
        let direct = walk.list_links(&asked, manifest, |_| AncestorKind::Direct)?;
        for onward in direct {
            walk.expand(onward, now)?;
        }
        Ok(walk.lineage)
    }

    /// Lists the links of `owner` not listed yet, as `kind` makes them, and returns every link to
    /// walk on, listed before or not: canonical, at a version its template has, not closing a
    /// cycle. The checks run in flattening's order (`locate_link`, then the cycle). A link to a
    /// template listed elsewhere is walked from here too: a cycle between two is on the stack.
    fn list_links(
        &mut self,
        owner: &EntryChecker,
        manifest: &Manifest,
        kind: impl Fn(&str) -> AncestorKind,
    ) -> Result<Vec<Onward>, StoreError> {
        let mut onward = Vec::new();
        for (label, linked) in links(manifest) {
            let Some(reference) = self.noted(owner.link(&label, linked)) else {
                continue;
            };
            let located = self.locate(owner, &reference)?;
            if self.closes_cycle(reference.name()) {
                continue;
            }
            self.list(reference.name(), kind(owner.template))?;
            if let Some(from) = located {
                onward.push(Onward { reference, from });
            }
        }
        Ok(onward)
    }

    /// Lists the templates the onward link's template links, read where the link says, then walks
    /// each in turn. A layer walked before (a diamond) adds nothing and is not opened again.
    fn expand(&mut self, onward: Onward, linker: Reading<'_>) -> Result<(), StoreError> {
        let name = onward.reference.name();
        if !self.walked.insert(LayerKey::of(name, &onward.from)) {
            return Ok(());
        }
        let opened = open_linked(self.library, onward.from, linker)?;
        let reading = opened.reading();
        let Some(manifest) = self.load(&onward.reference, reading)? else {
            return Ok(());
        };
        self.stack.push(name.to_string());
        let owner = EntryChecker {
            reading,
            template: name,
            format: manifest.format,
        };
        let reached = self.list_links(&owner, &manifest, |via| AncestorKind::Indirect {
            via: via.to_string(),
        })?;
        for linked in reached {
            self.expand(linked, reading)?;
        }
        self.stack.pop();
        Ok(())
    }

    /// Where the linked template is read, opening nothing; `None`, with the problem noted, for
    /// a version its template has no release of.
    fn locate(
        &mut self,
        owner: &EntryChecker,
        reference: &TemplateReference,
    ) -> Result<Option<ReadFrom>, StoreError> {
        let located = locate_link(self.library.releases, reference, owner.reading.from)?;
        if located.is_none() {
            self.note(LibraryError::UnknownVersion {
                reference: reference.clone(),
                linked_from: Some(owner.template.to_string()),
            });
        }
        Ok(located)
    }

    /// The linked template's manifest; `None`, with the problem noted, when missing or broken.
    fn load(
        &mut self,
        reference: &TemplateReference,
        reading: Reading<'_>,
    ) -> Result<Option<Manifest>, StoreError> {
        let name = reference.name();
        let Some(text) = reading.content.read_template(name)? else {
            let linked_from = self.stack.last().cloned();
            self.note(LibraryError::UnknownTemplate {
                template: reference.to_string(),
                linked_from,
            });
            return Ok(None);
        };
        Ok(self.noted(Manifest::parse(name, &text)))
    }

    fn closes_cycle(&mut self, linked: &str) -> bool {
        let Some(start) = self.stack.iter().position(|open| open == linked) else {
            return false;
        };
        let mut path = self.stack[start..].to_vec();
        path.push(linked.to_string());
        self.note(LibraryError::Cycle { path });
        true
    }

    /// Lists `template` as `kind`, unless it is listed already.
    fn list(&mut self, template: &str, kind: AncestorKind) -> Result<(), StoreError> {
        if !self.listed.insert(template.to_string()) {
            return Ok(());
        }
        let in_library = self.library.store.read_template(template)?.is_some();
        self.lineage.ancestors.push(Ancestor {
            template: template.to_string(),
            kind,
            in_library,
        });
        Ok(())
    }

    /// Keeps the first problem only, as flattening stops at its first.
    fn note(&mut self, problem: LibraryError) {
        self.lineage.problem.get_or_insert(problem);
    }

    /// The value read; `None`, with the problem noted, for a refusal: a link's name the library
    /// could never hold, or a linked manifest that does not read, as flattening refuses them.
    fn noted<T>(&mut self, read: Result<T, LibraryError>) -> Option<T> {
        read.map_err(|problem| self.note(problem)).ok()
    }
}

/// The template's links, each with the label a refusal names its entry by, its number counted
/// from 1 over all entries.
fn links(manifest: &Manifest) -> impl Iterator<Item = (String, &str)> {
    let numbered = manifest.items.iter().enumerate();
    numbered.filter_map(|(index, item)| match item {
        Item::Link(name) => Some((item.label(index + 1), name.as_str())),
        Item::Fragment(_) => None,
    })
}
