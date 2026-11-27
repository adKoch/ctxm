//! Join by link written to the git library (TSK-046): the core composes the template, the writer
//! stores it as one commit like a copy, without any fragment. A template following some sources
//! and copying others (TSK-069) is one commit too.

use ctxm_core::library::Library;
use ctxm_core::library::{
    compose, compose_link, flatten, ComposeRequest, ComposeSource, CopyError, Item, LibraryStore,
    LibraryWriter, LinkRequest, Manifest,
};

use super::builder::TestRepository;
use crate::GitLibrary;

const DESCRIPTION: &str = "Line one\n\nline two\n";

/// `mine` from `(source, follow)` pairs at the library's commit, with a description.
fn mixed(library: &GitLibrary, sources: &[(&str, bool)]) -> ComposeRequest {
    ComposeRequest {
        name: "mine".to_string(),
        sources: sources
            .iter()
            .map(|(template, follow)| ComposeSource {
                template: template.to_string(),
                follow: *follow,
            })
            .collect(),
        commit: library.commit(),
        description: Some(DESCRIPTION.to_string()),
    }
}

fn request(name: &str, sources: &[&str]) -> LinkRequest {
    LinkRequest {
        name: name.to_string(),
        sources: sources.iter().map(|source| source.to_string()).collect(),
    }
}

#[test]
fn a_linked_template_is_one_commit_holding_only_its_template_toml() {
    let repository = TestRepository::from_fixtures();
    let before = repository.head_id();
    let library = repository.library();
    let plan = compose_link(
        Library::of(&library),
        &request("my-game", &["game", "rust"]),
    )
    .unwrap();

    let commit = library.store_copy(&plan).unwrap();

    assert_eq!(repository.commit_count(), 2);
    let (parents, message) = repository.commit_details(&commit);
    assert_eq!(parents, std::slice::from_ref(&before));
    assert_eq!(message, "Link game, rust into template my-game");
    let linked = repository.library_at(&commit);
    let text = linked.read_template("my-game").unwrap().unwrap();
    let manifest = Manifest::parse("my-game", &text).unwrap();
    let links: Vec<Item> = vec![
        Item::Link("game".to_string()),
        Item::Link("rust".to_string()),
    ];
    assert_eq!(manifest.items, links);
    let joined = flatten(Library::of(&linked), "my-game").unwrap();
    assert!(!joined.entries.is_empty());
    assert!(repository.status().is_empty(), "{:?}", repository.status());
    let mut new_files = repository.working_files();
    new_files.retain(|file| file.contains("my-game"));
    assert_eq!(new_files, ["local/templates/my-game/template.toml"]);
}

#[test]
fn a_template_following_one_source_and_copying_another_is_one_commit() {
    let repository = TestRepository::from_fixtures();
    let design = "[[entry]]\nfragment = \"game/design.md\"\ntarget = \"docs/design.md\"\n";
    repository.write("local/templates/design/template.toml", design);
    repository.commit_all("design");
    let library = repository.library();
    let plan = compose(
        Library::of(&library),
        &mixed(&library, &[("rust", true), ("design", false)]),
    )
    .unwrap();

    let commit = library.store_copy(&plan).unwrap();

    assert_eq!(repository.commit_count(), 3);
    let (_, message) = repository.commit_details(&commit);
    assert_eq!(message, "Link rust and copy design into template mine");
    let stored = repository.library_at(&commit);
    let text = stored.read_template("mine").unwrap().unwrap();
    let manifest = Manifest::parse("mine", &text).unwrap();
    assert_eq!(manifest.description.as_deref(), Some(DESCRIPTION));
    assert_eq!(manifest.items[0], Item::Link("rust".to_string()));
    assert!(stored
        .read_fragment("mine/game/design.md")
        .unwrap()
        .is_some());
    assert!(repository.status().is_empty(), "{:?}", repository.status());
}

#[test]
fn a_refused_link_stores_nothing() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    let error = compose_link(Library::of(&library), &request("rust", &["game"])).unwrap_err();

    assert_eq!(error, CopyError::TemplateExists("rust".to_string()));
    assert_eq!(repository.commit_count(), 1);
}
