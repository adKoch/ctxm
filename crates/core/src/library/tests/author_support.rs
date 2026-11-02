//! Builders for the authoring tests: requests, entries and the plan read back.

use std::collections::BTreeMap;

use crate::library::{
    AuthorPlan, AuthorRequest, AuthoredEntry, AuthoredFile, FragmentSource, Item, Manifest,
    WrittenFragment,
};

pub fn request(name: &str, entries: Vec<AuthoredEntry>) -> AuthorRequest {
    AuthorRequest {
        name: name.to_string(),
        description: None,
        variables: BTreeMap::new(),
        entries,
    }
}

/// Content written for the entry at `path` below the template's own folder.
pub fn written(path: &str, content: &str) -> FragmentSource {
    FragmentSource::Written(WrittenFragment {
        path: path.to_string(),
        bytes: content.as_bytes().to_vec(),
        executable: false,
    })
}

pub fn executable(path: &str, content: &str) -> FragmentSource {
    FragmentSource::Written(WrittenFragment {
        path: path.to_string(),
        bytes: content.as_bytes().to_vec(),
        executable: true,
    })
}

pub fn kept(fragment: &str) -> FragmentSource {
    FragmentSource::Kept(fragment.to_string())
}

pub fn file(target: &str, merge_type: Option<&str>, fragment: FragmentSource) -> AuthoredEntry {
    AuthoredEntry::File(AuthoredFile {
        target: target.to_string(),
        merge_type: merge_type.map(str::to_string),
        render: false,
        fragment,
    })
}

pub fn rendered(entry: AuthoredEntry) -> AuthoredEntry {
    match entry {
        AuthoredEntry::File(file) => AuthoredEntry::File(AuthoredFile {
            render: true,
            ..file
        }),
        link => link,
    }
}

pub fn link(name: &str) -> AuthoredEntry {
    AuthoredEntry::Link(name.to_string())
}

pub fn read_back(plan: &AuthorPlan) -> Manifest {
    Manifest::parse(&plan.template, &plan.manifest).expect("the planned template.toml reads")
}

pub fn written_paths(plan: &AuthorPlan) -> Vec<&str> {
    plan.writes
        .iter()
        .map(|write| write.path.as_str())
        .collect()
}

/// What an item names in a project: its target, or a link's template.
pub fn target(item: &Item) -> String {
    match item {
        Item::Fragment(fragment) => fragment.target.clone(),
        Item::Link(name) => name.clone(),
    }
}

pub fn fragment(item: &Item) -> String {
    match item {
        Item::Fragment(fragment) => fragment.fragment.clone(),
        Item::Link(name) => name.clone(),
    }
}
