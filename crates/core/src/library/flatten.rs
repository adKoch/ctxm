//! Flattening: links expanded in place, a template reached twice included once, own entries
//! overriding linked ones (ADR-003). A link with a version reads its template, and everything
//! that template brings, as at that release (`reading.rs`).

mod level;

use std::collections::{BTreeMap, HashSet};

use super::entry::EntryChecker;
use super::error::LibraryError;
use super::flattened::{settle, Candidate, FlatEntry, Flattened};
use super::handle::Library;
use super::manifest::{Item, Manifest};
use super::paths::check_relative;
use super::reading::{locate_link, open_linked, Reading};
use super::version::TemplateReference;

use level::Level;

/// Resolves `template` and everything it links into one ordered list. Nothing is returned when
/// any template reached is broken, in a cycle or unsafe (ADR-008), or a link names a version its
/// template has no release of.
///
/// Two entries with the same fragment and target are one entry: it keeps the position of its
/// first appearance, and the outer template's settings win over a linked template's.
pub fn flatten(library: Library<'_>, template: &str) -> Result<Flattened, LibraryError> {
    flatten_list(library, &[template.to_string()])
}

/// Resolves an ordered list of templates as one whole, as if a links-only template linked them in
/// that order (ADR-022 §1). The whole has no name of its own: every entry's `source` is a real
/// template and `template` lists the names (`a, b`). A missing, broken or looping template is
/// refused as when a template links it. The names are names: none is read at a version.
pub fn flatten_list(library: Library<'_>, templates: &[String]) -> Result<Flattened, LibraryError> {
    let mut walk = Walk {
        library,
        stack: Vec::new(),
        included: HashSet::new(),
    };
    let now = Reading::now(library.store);
    let mut whole = Vec::new();
    let mut variables = BTreeMap::new();
    for template in templates {
        let part = walk.include_listed(template, now)?;
        whole.extend(part.entries.into_iter().map(Candidate::linked));
        variables.extend(part.variables);
    }
    Ok(Flattened {
        template: templates.join(", "),
        entries: settle(whole),
        variables,
    })
}

#[derive(Default)]
struct Part {
    entries: Vec<FlatEntry>,
    variables: BTreeMap<String, String>,
}

struct Walk<'a> {
    library: Library<'a>,
    /// Templates being flattened right now, outermost first: a link back into one is a cycle.
    stack: Vec<String>,
    /// Templates already flattened: reached again (a diamond), they add nothing (ADR-003), at
    /// any version: two versions of one template side by side (REQ-010 §2.4) are not read yet.
    included: HashSet<String>,
}

/// How the walk names a template it includes: its name, the text that named it (`coding@2.0`
/// for a link at a version), and the template linking it, if any.
struct Named<'r> {
    name: &'r str,
    written: &'r str,
    linked_from: Option<&'r str>,
}

impl Walk<'_> {
    /// A template named by the caller, not by a link: its name is checked as `flatten`'s is.
    fn include_listed(&mut self, name: &str, now: Reading<'_>) -> Result<Part, LibraryError> {
        check_relative(name).map_err(|problem| LibraryError::InvalidName {
            name: name.to_string(),
            problem,
        })?;
        if !self.enters(name)? {
            return Ok(Part::default());
        }
        let named = Named {
            name,
            written: name,
            linked_from: None,
        };
        self.include(&named, now)
    }

    /// A linked template, read where its link says. The version is looked up before the cycle
    /// and diamond checks, as the lineage looks it up (`locate_link`), and the release is
    /// opened only for a template the walk goes into.
    fn include_link(
        &mut self,
        reference: &TemplateReference,
        linked_from: &str,
        linker: Reading<'_>,
    ) -> Result<Part, LibraryError> {
        let located = locate_link(self.library.releases, reference, linker.from)?;
        let from = located.ok_or_else(|| LibraryError::UnknownVersion {
            reference: reference.clone(),
            linked_from: linked_from.to_string(),
        })?;
        if !self.enters(reference.name())? {
            return Ok(Part::default());
        }
        let opened = open_linked(self.library, from, linker)?;
        let written = reference.to_string();
        let named = Named {
            name: reference.name(),
            written: &written,
            linked_from: Some(linked_from),
        };
        self.include(&named, opened.reading())
    }

    /// Whether the walk goes into `name`: a link back into a template being flattened is a
    /// cycle; a template already flattened (a diamond) is not gone into again.
    fn enters(&self, name: &str) -> Result<bool, LibraryError> {
        if let Some(path) = self.cycle_through(name) {
            return Err(LibraryError::Cycle { path });
        }
        Ok(!self.included.contains(name))
    }

    fn include(&mut self, named: &Named, reading: Reading<'_>) -> Result<Part, LibraryError> {
        let name = named.name;
        let manifest = load(named, reading)?;
        self.stack.push(name.to_string());
        let part = self.expand(name, manifest, reading);
        self.stack.pop();
        self.included.insert(name.to_string());
        part
    }

    fn cycle_through(&self, name: &str) -> Option<Vec<String>> {
        let start = self.stack.iter().position(|open| open == name)?;
        let mut path = self.stack[start..].to_vec();
        path.push(name.to_string());
        Some(path)
    }

    fn expand(
        &mut self,
        name: &str,
        manifest: Manifest,
        reading: Reading<'_>,
    ) -> Result<Part, LibraryError> {
        let mut level = Level::new(EntryChecker {
            reading,
            template: name,
        });
        for (index, item) in manifest.items.iter().enumerate() {
            self.add_item(&mut level, index + 1, item)?;
        }
        level.variables.extend(manifest.variables);
        Ok(Part {
            entries: settle(level.candidates),
            variables: level.variables,
        })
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

/// The template's manifest, read where the template is read.
fn load(named: &Named, reading: Reading<'_>) -> Result<Manifest, LibraryError> {
    match reading.content.read_template(named.name)? {
        Some(text) => Manifest::parse(named.name, &text),
        None => Err(LibraryError::UnknownTemplate {
            template: named.written.to_string(),
            linked_from: named.linked_from.map(str::to_string),
        }),
    }
}
