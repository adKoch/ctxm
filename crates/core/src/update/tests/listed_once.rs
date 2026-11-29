//! A whole-project read lists the store's releases once, whatever the number of templates:
//! `update --all`, the API's incoming and the project's status (`ListedOnce`).

use super::pin_support::{only, Pinned};
use crate::history::load_history;
use crate::library::tests::counted_listings::CountedListings;
use crate::library::Library;
use crate::status::project_versions;
use crate::update::{plan_scoped_update, ScopedUpdate, UpdateRequest, UpdateScope, UpdateTo};

use super::builtins;

fn counted_over(library: &Pinned) -> CountedListings<'_> {
    CountedListings::of(&library.library)
}

// catches: `update --all` asking the store for each template's releases again, so its time grows
// with the templates times the tags.
#[test]
fn updating_every_template_lists_the_stores_releases_once() {
    let library = Pinned::new();
    let project = library.applied();
    let counted = counted_over(&library);
    let (project_builtins, values) = (builtins(), Default::default());
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit: &library.commits[2],
        values: &values,
        project: &project_builtins,
    };
    let scoped = ScopedUpdate {
        request,
        scope: UpdateScope::Every,
    };
    let handle = Library {
        store: &library.now,
        releases: &counted,
    };

    plan_scoped_update(handle, &project, &scoped).unwrap();

    assert_eq!(counted.listings(), (0, 1));
}

// catches: the one-template update losing its own listing (it reads only that template's tags).
#[test]
fn updating_one_template_asks_for_its_releases_alone() {
    let library = Pinned::new();
    let project = library.applied();
    let counted = counted_over(&library);
    let (project_builtins, values) = (builtins(), Default::default());
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit: &library.commits[2],
        values: &values,
        project: &project_builtins,
    };
    let scope = only(UpdateTo::Latest);
    let handle = Library {
        store: &library.now,
        releases: &counted,
    };

    plan_scoped_update(handle, &project, &ScopedUpdate { request, scope }).unwrap();

    assert_eq!(counted.listings().1, 0);
}

// catches: the project's status asking the store for each template's releases again.
#[test]
fn the_project_status_lists_the_stores_releases_once() {
    let library = Pinned::new();
    let project = library.applied();
    let templates = load_history(&project).unwrap().unwrap().templates;
    let counted = counted_over(&library);
    let handle = Library {
        store: &library.now,
        releases: &counted,
    };

    project_versions(handle, &templates).unwrap();

    assert_eq!(counted.listings().1, 1);
    assert_eq!(counted.listings().0, 0);
}
