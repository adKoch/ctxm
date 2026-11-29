//! Every path that flattens a template is given the library with its releases: through a library
//! that has releases each path plans what it plans through the same content with none. An update
//! reads the releases, so a path that drops them shows in its pin; for the other paths these
//! hold that passing the releases changes nothing.

use std::collections::BTreeMap;

use super::apply_at_commit::{plan_first_at_any_commit, plan_first_in_any_commit};
use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::apply::ApplyRequest;
use crate::draft::{plan_draft, preview_draft, Draft, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::library::{
    compose, compose_copy, compose_link, flatten, lineage, plan_new_template, AuthorRequest,
    AuthoredEntry, ComposeRequest, ComposeSource, CopyRequest, Library, LinkRequest, Manifest,
    ReleaseStore,
};
use crate::rendering::ProjectBuiltins;
use crate::update::{plan_update, UpdateRequest};

const TEMPLATE: &str = "[[entry]]\nfragment = \"rule.md\"\ntarget = \"RULE.md\"\n";

fn content() -> MemoryStore {
    MemoryStore::default()
        .with_template("go", TEMPLATE)
        .with_fragment_bytes("rule.md", b"Use go.\n")
}

/// What `plan` gives through the content with a release of `go`, and through the content alone.
fn with_and_without<Planned>(plan: impl Fn(Library<'_>) -> Planned) -> (Planned, Planned) {
    let store = content();
    let past = MemoryLibrary::new(content()).with_release("go", "1.0", 100);
    let with = plan(Library {
        store: &store,
        releases: &past,
    });
    (with, plan(Library::of(&store)))
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

fn apply_request<'a>(
    values: &'a BTreeMap<String, String>,
    project: &'a ProjectBuiltins,
) -> ApplyRequest<'a> {
    ApplyRequest {
        template: "go",
        source: "local",
        commit: "c1c1",
        values,
        project,
    }
}

fn draft() -> Draft {
    Draft {
        templates: vec!["go".to_string()],
        pins: Default::default(),
        values: BTreeMap::new(),
        commit: "c1c1".to_string(),
        own: Vec::new(),
    }
}

// catches: an overlay's library (an author's, a copy's) that loses the releases it was made from.
#[test]
fn a_library_over_another_view_of_the_content_keeps_its_releases() {
    let (store, view) = (content(), MemoryStore::default());
    let past = MemoryLibrary::new(content()).with_release("go", "1.0", 100);
    let library = Library {
        store: &store,
        releases: &past,
    };

    let over = library.over(&view);

    assert_eq!(over.releases.list_releases("go"), past.list_releases("go"));
    assert_eq!(over.store.read_template("go").unwrap(), None);
}

// catches: flattening or a lineage that refuses, or answers otherwise, once its library has
// releases.
#[test]
fn flattening_and_a_lineage_give_the_same_with_releases() {
    let manifest = Manifest::parse("go", TEMPLATE).unwrap();
    let (with, without) = with_and_without(|library| {
        let flattened = flatten(library, "go").unwrap();
        (flattened, lineage(library, "go", &manifest).unwrap())
    });

    assert_eq!(with, without);
}

// catches: an apply or an update that refuses, or plans other files, once its library has
// releases, or an update whose library lost them, so its pin is not the release's version (its id
// differs for that pin).
#[test]
fn applying_and_updating_plan_the_same_with_releases() {
    let (values, project) = (BTreeMap::new(), builtins());
    let mut applied = MemoryProject::default();
    let first = plan_first_in_any_commit(&content(), &applied, &apply_request(&values, &project));
    applied.write_all(first.unwrap().write_plan()).unwrap();
    let update = UpdateRequest {
        template: "go",
        source: "local",
        commit: "c2c2",
        values: &values,
        project: &project,
    };

    let (with, without) = with_and_without(|library| {
        let request = apply_request(&values, &project);
        let apply = plan_first_at_any_commit(library, &MemoryProject::default(), &request).unwrap();
        (
            apply.id().to_string(),
            plan_update(library, &applied, &update).unwrap(),
        )
    });

    assert_eq!(with.0, without.0);
    assert_eq!(with.1.files(), without.1.files());
    let pin = &with.1.history().templates[0].pin;
    assert_eq!(pin.version(), Some(&version("1.0")), "{pin:?}");
}

// catches: a draft's plan or preview that refuses, or plans otherwise, once its library has
// releases.
#[test]
fn a_draft_plans_and_previews_the_same_with_releases() {
    let (draft, project) = (draft(), builtins());
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1c1",
        project: &project,
    };

    let (with, without) = with_and_without(|library| {
        let plan = plan_draft(library, &MemoryProject::default(), &request).unwrap();
        let preview = preview_draft(library, &MemoryProject::default(), &request).unwrap();
        (plan.plan().id().to_string(), preview.id)
    });

    assert_eq!(with, without);
}

// catches: a copy, a composition, a link or a new template that refuses, or plans otherwise, once
// its library has releases.
#[test]
fn copying_composing_linking_and_authoring_plan_the_same_with_releases() {
    let sources = vec!["go".to_string()];
    let (with, without) = with_and_without(|library| {
        let copy = CopyRequest {
            name: "go-copy".to_string(),
            sources: sources.clone(),
            commit: "c1c1".to_string(),
        };
        let composed = ComposeRequest {
            name: "go-mix".to_string(),
            sources: vec![ComposeSource {
                template: "go".to_string(),
                follow: false,
            }],
            commit: "c1c1".to_string(),
            description: None,
        };
        let link = LinkRequest {
            name: "go-link".to_string(),
            sources: sources.clone(),
        };
        let authored = AuthorRequest {
            name: "go-own".to_string(),
            description: None,
            variables: BTreeMap::new(),
            entries: vec![AuthoredEntry::Link("go".to_string())],
        };
        (
            compose_copy(library, &copy).unwrap(),
            compose(library, &composed).unwrap(),
            compose_link(library, &link).unwrap(),
            plan_new_template(library, &authored).unwrap(),
        )
    });

    assert_eq!(with, without);
}
