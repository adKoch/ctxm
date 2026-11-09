//! The template as stored, as a request the added entries are appended to: its description,
//! variables and entries, each fragment kept where it is.

use ctxm_core::library::{
    AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, Item, LibraryStore, Manifest,
};
use ctxm_library_git::GitLibrary;

/// A template that cannot be read gives an empty request: the planner reads it again and names
/// the reason (unknown, malformed, unreadable).
pub(super) fn of(library: &GitLibrary, name: &str) -> AuthorRequest {
    let mut request = AuthorRequest {
        name: name.to_string(),
        description: None,
        variables: Default::default(),
        entries: Vec::new(),
    };
    if let Some(manifest) = stored_manifest(library, name) {
        request.description = manifest.description;
        request.variables = manifest.variables;
        request.entries = manifest.items.into_iter().map(kept).collect();
    }
    request
}

fn stored_manifest(library: &GitLibrary, name: &str) -> Option<Manifest> {
    let text = library.read_template(name).ok().flatten()?;
    Manifest::parse(name, &text).ok()
}

fn kept(item: Item) -> AuthoredEntry {
    match item {
        Item::Link(name) => AuthoredEntry::Link(name),
        Item::Fragment(fragment) => AuthoredEntry::File(AuthoredFile {
            target: fragment.target,
            merge_type: fragment.merge_type,
            render: fragment.render,
            fragment: FragmentSource::Kept(fragment.fragment),
        }),
    }
}

/// The fragment paths the template's entries use now, files and folders.
pub(super) fn kept_fragments(request: &AuthorRequest) -> Vec<String> {
    let kept = request.entries.iter().filter_map(|entry| match entry {
        AuthoredEntry::File(AuthoredFile {
            fragment: FragmentSource::Kept(path),
            ..
        }) => Some(path.clone()),
        _ => None,
    });
    kept.collect()
}
