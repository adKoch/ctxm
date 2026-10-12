//! Join by link written to the git library (TSK-046): the core composes the template, the writer
//! stores it as one commit like a copy, without any fragment.

use ctxm_core::library::{
    compose_link, flatten, CopyError, Item, LibraryStore, LibraryWriter, LinkRequest, Manifest,
};

use super::builder::TestRepository;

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
    let plan = compose_link(&library, &request("my-game", &["game", "rust"])).unwrap();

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
    let joined = flatten(&linked, "my-game").unwrap();
    assert!(!joined.entries.is_empty());
    assert!(repository.status().is_empty(), "{:?}", repository.status());
    let mut new_files = repository.working_files();
    new_files.retain(|file| file.contains("my-game"));
    assert_eq!(new_files, ["local/templates/my-game/template.toml"]);
}

#[test]
fn a_refused_link_stores_nothing() {
    let repository = TestRepository::from_fixtures();
    let library = repository.library();

    let error = compose_link(&library, &request("rust", &["game"])).unwrap_err();

    assert_eq!(error, CopyError::TemplateExists("rust".to_string()));
    assert_eq!(repository.commit_count(), 1);
}
