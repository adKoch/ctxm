//! Flattening: links expanded in place, a template reached twice included once, own entries
//! overriding linked ones (ADR-003).

use std::collections::{BTreeMap, HashMap, HashSet};

use super::entry::EntryChecker;
use super::error::LibraryError;
use super::flattened::{FlatEntry, Flattened};
use super::manifest::{FragmentItem, Item, Manifest};
use super::paths::check_relative;
use super::store::LibraryStore;

/// Resolves `template` and everything it links into one ordered list. Nothing is returned when
/// any template reached is broken, in a cycle or unsafe (ADR-008).
///
/// Two entries with the same fragment and target are one entry: it keeps the position of its
/// first appearance, and the outer template's settings win over a linked template's.
pub fn flatten(store: &dyn LibraryStore, template: &str) -> Result<Flattened, LibraryError> {
    check_relative(template).map_err(|problem| LibraryError::InvalidName {
        name: template.to_string(),
        problem,
    })?;
    let mut walk = Walk {
        store,
        stack: Vec::new(),
        included: HashSet::new(),
    };
    let part = walk.include(template, None)?;
    Ok(Flattened {
        template: template.to_string(),
        entries: part.entries,
        variables: part.variables,
    })
}

#[derive(Default)]
struct Part {
    entries: Vec<FlatEntry>,
    variables: BTreeMap<String, String>,
}

struct Walk<'a> {
    store: &'a dyn LibraryStore,
    /// Templates being flattened right now, outermost first: a link back into one is a cycle.
    stack: Vec<String>,
    /// Templates already flattened: reached again (a diamond), they add nothing (ADR-003).
    included: HashSet<String>,
}

/// An entry on its way to the final list; `own` entries beat linked ones.
struct Candidate {
    entry: FlatEntry,
    own: bool,
}

/// What one template contributes while its items are walked, before overrides are settled.
struct Level<'a> {
    checker: EntryChecker<'a>,
    candidates: Vec<Candidate>,
    variables: BTreeMap<String, String>,
    own_keys: HashSet<(String, String)>,
}

impl Walk<'_> {
    fn include(&mut self, name: &str, linked_from: Option<&str>) -> Result<Part, LibraryError> {
        if let Some(path) = self.cycle_through(name) {
            return Err(LibraryError::Cycle { path });
        }
        if self.included.contains(name) {
            return Ok(Part::default());
        }
        let manifest = self.load(name, linked_from)?;
        self.stack.push(name.to_string());
        let part = self.expand(name, manifest);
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

    fn load(&self, name: &str, linked_from: Option<&str>) -> Result<Manifest, LibraryError> {
        match self.store.read_template(name)? {
            Some(text) => Manifest::parse(name, &text),
            None => Err(LibraryError::UnknownTemplate {
                template: name.to_string(),
                linked_from: linked_from.map(str::to_string),
            }),
        }
    }

    fn expand(&mut self, name: &str, manifest: Manifest) -> Result<Part, LibraryError> {
        let mut level = Level::new(EntryChecker {
            store: self.store,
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
            Item::Link(target) => {
                level.checker.link(&label, target)?;
                let linked = self.include(target, Some(level.checker.template))?;
                level.add_linked(linked);
                Ok(())
            }
            Item::Fragment(fragment) => level.add_own(&label, fragment),
        }
    }
}

impl<'a> Level<'a> {
    fn new(checker: EntryChecker<'a>) -> Self {
        Self {
            checker,
            candidates: Vec::new(),
            variables: BTreeMap::new(),
            own_keys: HashSet::new(),
        }
    }

    fn add_linked(&mut self, linked: Part) {
        let entries = linked.entries.into_iter();
        self.candidates
            .extend(entries.map(|entry| Candidate { entry, own: false }));
        self.variables.extend(linked.variables);
    }

    fn add_own(&mut self, label: &str, fragment: &FragmentItem) -> Result<(), LibraryError> {
        let entry = self.checker.fragment(label, fragment)?;
        let key = (entry.fragment.clone(), entry.target.clone());
        if !self.own_keys.insert(key) {
            return Err(self.checker.duplicate(label));
        }
        self.candidates.push(Candidate { entry, own: true });
        Ok(())
    }
}

/// Keeps one entry per fragment and target at the place of its first appearance: an own entry
/// beats a linked one, otherwise the later one wins.
fn settle(candidates: Vec<Candidate>) -> Vec<FlatEntry> {
    let mut order: Vec<(String, String)> = Vec::new();
    let mut winners: HashMap<(String, String), Candidate> = HashMap::new();
    for candidate in candidates {
        let key = (
            candidate.entry.fragment.clone(),
            candidate.entry.target.clone(),
        );
        match winners.get(&key) {
            None => order.push(key.clone()),
            Some(held) if held.own && !candidate.own => continue,
            Some(_) => {}
        }
        winners.insert(key, candidate);
    }
    order
        .into_iter()
        .filter_map(|key| winners.remove(&key))
        .map(|candidate| candidate.entry)
        .collect()
}
