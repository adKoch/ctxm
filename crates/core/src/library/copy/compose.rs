//! Composing a template that follows some sources and copies others (ADR-017): a followed source
//! is a `link` entry at its place, a copied source's entries are owned copies at its place.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::clash::{check_clashes, key, Key, Part};
use super::links_to;
use super::template_text::{Planned, TemplateText};
use super::{check_request, flatten_sources, fragments, ComposeError, CopyPlan};
use crate::library::flatten::flatten;
use crate::library::overlay::TemplateOverlay;
use crate::library::{FlatEntry, Flattened, Library};

/// One source of the new template: followed (joined by link) or copied (joined by copy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeSource {
    pub template: String,
    pub follow: bool,
}

/// What to compose: the sources in the order they are applied, into a template of a new name.
/// `commit` is the library commit the store is pinned to; it is recorded in `forked-from` for
/// every copied source. `description` (Markdown, any number of lines) is stored as given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposeRequest {
    pub name: String,
    pub sources: Vec<ComposeSource>,
    pub commit: String,
    pub description: Option<String>,
}

/// What the new template holds at one source's place.
enum Place<'a> {
    Link(&'a str),
    Own(Vec<FlatEntry>),
}

/// Composes the new template. It flattens to what linking every source in order gives. It is
/// refused, before anything is returned, as `compose_copy` refuses, and when a copied and a
/// followed source set the same variable or the same fragment and target (ADR-017).
pub fn compose(library: Library<'_>, request: &ComposeRequest) -> Result<CopyPlan, ComposeError> {
    let names: Vec<String> = request
        .sources
        .iter()
        .map(|source| source.template.clone())
        .collect();
    check_request(library.store, &request.name, &names)?;
    let joined = flatten_sources(library, &request.name, &names)?;
    let linking = TemplateOverlay::new(library.store, &request.name, links_to(&names));
    let parts = flatten_each(library.over(&linking), request)?;
    check_clashes(&parts)?;
    let places = places(&joined, &parts);
    let owned: Vec<FlatEntry> = places.iter().flat_map(owned_in).cloned().collect();
    let copies = fragments::copy_all(library, &request.name, &owned)?;
    fragments::check_free(library.store, &copies)?;
    let variables = owned_variables(&joined, &parts);
    let manifest = text(request, variables, &places).render();
    Ok(CopyPlan::composed(request, manifest, copies))
}

/// Every source flattened on its own, in the library where the new template links them all.
fn flatten_each<'a>(
    linked: Library<'_>,
    request: &'a ComposeRequest,
) -> Result<Vec<Part<'a>>, ComposeError> {
    request
        .sources
        .iter()
        .map(|source| {
            let flattened = flatten(linked, &source.template)?;
            Ok(Part { source, flattened })
        })
        .collect()
}

/// A copied source owns the entries it brings first (in its own order), with the settings the
/// joined result gives them, so a later copied source still overrides an earlier one. Without a
/// clash this is exactly the joined order.
fn places<'a>(joined: &'a Flattened, parts: &'a [Part<'a>]) -> Vec<Place<'a>> {
    let settings: HashMap<Key<'a>, &FlatEntry> = joined
        .entries
        .iter()
        .map(|entry| (key(entry), entry))
        .collect();
    let mut seen: HashSet<Key<'a>> = HashSet::new();
    parts
        .iter()
        .map(|part| place(part, &mut seen, &settings))
        .collect()
}

/// The keys a source brings first are taken by it, whether it is followed or copied.
fn place<'a>(
    part: &'a Part<'a>,
    seen: &mut HashSet<Key<'a>>,
    settings: &HashMap<Key<'a>, &FlatEntry>,
) -> Place<'a> {
    let brought: Vec<Key<'a>> = part
        .flattened
        .entries
        .iter()
        .map(key)
        .filter(|brought| seen.insert(*brought))
        .collect();
    if part.source.follow {
        return Place::Link(&part.source.template);
    }
    let entries = brought.iter().filter_map(|brought| settings.get(brought));
    Place::Own(entries.map(|entry| (*entry).clone()).collect())
}

fn owned_in<'a>(place: &'a Place<'_>) -> &'a [FlatEntry] {
    match place {
        Place::Link(_) => &[],
        Place::Own(entries) => entries,
    }
}

fn text<'a>(
    request: &'a ComposeRequest,
    variables: BTreeMap<&'a str, &'a str>,
    places: &'a [Place<'a>],
) -> TemplateText<'a> {
    TemplateText {
        name: &request.name,
        description: request.description.as_deref(),
        forked_from: forked_from(request),
        variables,
        items: places.iter().flat_map(planned).collect(),
    }
}

fn forked_from(request: &ComposeRequest) -> Vec<String> {
    request
        .sources
        .iter()
        .filter(|source| !source.follow)
        .map(|source| format!("{}@{}", source.template, request.commit))
        .collect()
}

/// The joined defaults of the variables a copied source sets; a followed source's come by link.
fn owned_variables<'a>(joined: &'a Flattened, parts: &[Part<'_>]) -> BTreeMap<&'a str, &'a str> {
    let copied: HashSet<&str> = parts
        .iter()
        .filter(|part| !part.source.follow)
        .flat_map(|part| part.flattened.variables.keys().map(String::as_str))
        .collect();
    joined
        .variables
        .iter()
        .filter(|(name, _)| copied.contains(name.as_str()))
        .map(|(name, default)| (name.as_str(), default.as_str()))
        .collect()
}

fn planned<'a>(place: &'a Place<'a>) -> Vec<Planned<'a>> {
    match place {
        Place::Link(source) => vec![Planned::Link(source)],
        Place::Own(entries) => entries.iter().map(Planned::Own).collect(),
    }
}
