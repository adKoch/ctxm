//! What a template inherits from (REQ-006): the templates it links, directly or through another
//! template, and the sources it was forked from. Read from the `template.toml`s as they are, never
//! failing on a broken link: the first problem met is kept beside what could be read.

use std::collections::HashSet;

use super::entry::EntryChecker;
use super::error::LibraryError;
use super::handle::Library;
use super::manifest::{Item, Manifest};
use super::paths::check_relative;
use super::store::{LibraryStore, StoreError};

/// The templates one template inherits from: its direct links in their order, then the
/// templates reached through them (each once, depth first), then its forked-from sources in copy
/// order. `problem` is the first broken link, cycle or unreadable linked template met, as
/// flattening would report it; the walk goes on past it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lineage {
    pub ancestors: Vec<Ancestor>,
    pub problem: Option<LibraryError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ancestor {
    pub template: String,
    pub kind: AncestorKind,
    /// Whether the library holds a template of this name now.
    pub in_library: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AncestorKind {
    /// Linked by the template itself; a template also reached through another link stays direct
    /// (REQ-006 §2a.3).
    Direct,
    /// Reached through links; `via` is the template whose link reaches it first (REQ-006 §2a.2).
    Indirect { via: String },
    /// A join-by-copy source (`forked-from`); `commit` is `None` when the entry has no `@`.
    Forked { commit: Option<String> },
}

/// The lineage of `template`, whose parsed `template.toml` is `manifest`. Only a store that
/// cannot answer is an error.
pub fn lineage(
    library: Library,
    template: &str,
    manifest: &Manifest,
) -> Result<Lineage, StoreError> {
    let mut walk = Walk {
        store: library.store,
        stack: vec![template.to_string()],
        listed: HashSet::from([template.to_string()]),
        walked: HashSet::new(),
        lineage: Lineage {
            ancestors: Vec::new(),
            problem: None,
        },
    };
    let direct = walk.list_links(template, manifest, |_| AncestorKind::Direct)?;
    for name in direct {
        walk.expand(&name)?;
    }
    walk.list_forks(manifest)?;
    Ok(walk.lineage)
}

struct Walk<'a> {
    store: &'a dyn LibraryStore,
    /// Templates whose links are being walked, the asked one first: a link back into one is a cycle.
    stack: Vec<String>,
    /// Linked templates already listed, and the asked one: each is listed once.
    listed: HashSet<String>,
    /// Templates whose links were walked, or are being walked: each is walked once.
    walked: HashSet<String>,
    lineage: Lineage,
}

impl Walk<'_> {
    /// Lists the links of `owner` not listed yet, as `kind` makes them, and returns every link to
    /// walk on, listed before or not: canonical and not closing a cycle. A link to a template
    /// listed elsewhere is still walked from here, so a cycle between two listed templates is
    /// found on the stack, as flattening finds it.
    fn list_links(
        &mut self,
        owner: &str,
        manifest: &Manifest,
        kind: impl Fn(&str) -> AncestorKind,
    ) -> Result<Vec<String>, StoreError> {
        let mut onward = Vec::new();
        for (number, linked) in links(manifest) {
            if self.is_refused(owner, number, linked) || self.closes_cycle(linked) {
                continue;
            }
            if self.listed.insert(linked.to_string()) {
                let in_library = self.store.read_template(linked)?.is_some();
                self.add(linked, kind(owner), in_library);
            }
            onward.push(linked.to_string());
        }
        Ok(onward)
    }

    /// Lists the templates `name` links, then walks each of them in turn. A template walked
    /// before (a diamond) adds nothing; one on the stack never gets here (`closes_cycle`).
    fn expand(&mut self, name: &str) -> Result<(), StoreError> {
        if !self.walked.insert(name.to_string()) {
            return Ok(());
        }
        let Some(manifest) = self.load(name)? else {
            return Ok(());
        };
        self.stack.push(name.to_string());
        let reached = self.list_links(name, &manifest, |via| AncestorKind::Indirect {
            via: via.to_string(),
        })?;
        for linked in reached {
            self.expand(&linked)?;
        }
        self.stack.pop();
        Ok(())
    }

    /// The linked template's manifest; `None`, with the problem noted, when it is missing or broken.
    fn load(&mut self, name: &str) -> Result<Option<Manifest>, StoreError> {
        let Some(text) = self.store.read_template(name)? else {
            let linked_from = self.stack.last().cloned();
            self.note(LibraryError::UnknownTemplate {
                template: name.to_string(),
                linked_from,
            });
            return Ok(None);
        };
        Ok(Manifest::parse(name, &text)
            .map_err(|problem| self.note(problem))
            .ok())
    }

    /// A link name the library could never hold is refused as flattening refuses it.
    fn is_refused(&mut self, owner: &str, number: usize, linked: &str) -> bool {
        let checker = EntryChecker {
            store: self.store,
            template: owner,
        };
        let label = Item::Link(linked.to_string()).label(number);
        let refused = checker.link(&label, linked).err();
        refused.map(|problem| self.note(problem)).is_some()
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

    fn list_forks(&mut self, manifest: &Manifest) -> Result<(), StoreError> {
        for source in &manifest.forked_from {
            let (template, commit) = match source.rsplit_once('@') {
                Some((template, commit)) => (template, Some(commit.to_string())),
                None => (source.as_str(), None),
            };
            let in_library = self.holds(template)?;
            self.add(template, AncestorKind::Forked { commit }, in_library);
        }
        Ok(())
    }

    /// A name that is not canonical never reaches the store (`LibraryStore`).
    fn holds(&self, template: &str) -> Result<bool, StoreError> {
        if check_relative(template).is_err() {
            return Ok(false);
        }
        Ok(self.store.read_template(template)?.is_some())
    }

    fn add(&mut self, template: &str, kind: AncestorKind, in_library: bool) {
        self.lineage.ancestors.push(Ancestor {
            template: template.to_string(),
            kind,
            in_library,
        });
    }

    /// Keeps the first problem only, as flattening stops at its first.
    fn note(&mut self, problem: LibraryError) {
        self.lineage.problem.get_or_insert(problem);
    }
}

/// The template's links with their entry numbers, counted from 1 over all entries.
fn links(manifest: &Manifest) -> impl Iterator<Item = (usize, &str)> {
    let numbered = manifest.items.iter().enumerate();
    numbered.filter_map(|(index, item)| match item {
        Item::Link(name) => Some((index + 1, name.as_str())),
        Item::Fragment(_) => None,
    })
}
