//! Test support for updates with pins: a library with three commits and two releases, and a
//! project that applied its templates at the first commit as ctxm 0.7 did.
//!
//! `a` reads `a1` at the first commit, `a2` at the second and `a3` at the third; it was released
//! at 1.0 (first commit) and 2.0 (second). `b` changes at the third (`b1`, `b3`) and `c` too
//! (`c1`, `c3`); neither was ever released. Each template writes the file named after it.

use std::collections::BTreeMap;

use crate::apply::{ApplyRequest, Applying};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::{History, ProjectFiles, TemplatePin};
use crate::library::tests::apply_at_commit::plan_applying_in_any_commit;
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::Library;
use crate::update::{
    plan_scoped_update, ScopedUpdate, UpdateError, UpdatePlan, UpdateRequest, UpdateScope, UpdateTo,
};

use super::builtins;

pub struct Pinned {
    pub library: MemoryLibrary,
    /// The library as it is now: the third commit.
    pub now: MemoryStore,
    /// The library as it was at the first commit, as a caller opens it for a template pinned there.
    pub first: MemoryStore,
    pub commits: [String; 3],
}

fn at(a: &str, b: &str, c: &str) -> MemoryStore {
    let mut store = MemoryStore::default();
    for (name, text) in [("a", a), ("b", b), ("c", c)] {
        let template = format!("[[entry]]\nfragment = \"{name}.txt\"\ntarget = \"{name}.txt\"\n");
        store = store
            .with_template(name, &template)
            .with_fragment_bytes(&format!("{name}.txt"), text.as_bytes());
    }
    store
}

impl Pinned {
    pub fn new() -> Self {
        let first = MemoryLibrary::new(at("a1", "b1", "c1")).with_release("a", "1.0", 100);
        let first_id = first.commit();
        let second = first.with_commit(at("a2", "b1", "c1"));
        let second_id = second.commit();
        let third = second
            .with_release("a", "2.0", 200)
            .with_commit(at("a3", "b3", "c3"));
        let commits = [first_id, second_id, third.commit()];
        Self {
            library: third,
            now: at("a3", "b3", "c3"),
            first: at("a1", "b1", "c1"),
            commits,
        }
    }

    /// The library opened at the first commit.
    pub fn library_at_first(&self) -> Library<'_> {
        Library {
            store: &self.first,
            releases: &self.library,
        }
    }

    pub fn library(&self) -> Library<'_> {
        Library {
            store: &self.now,
            releases: &self.library,
        }
    }

    /// A project with `a`, `b` and `c` applied at the first commit, each pinned to it.
    pub fn applied(&self) -> MemoryProject {
        self.applied_in(["a", "b", "c"])
    }

    /// `applied`, with the templates applied, and so listed, in `order`.
    pub fn applied_in(&self, order: [&str; 3]) -> MemoryProject {
        let mut project = MemoryProject::default();
        for template in order {
            let (project_builtins, values) = (builtins(), BTreeMap::new());
            let request = ApplyRequest {
                template,
                source: "local",
                commit: &self.commits[0],
                values: &values,
                project: &project_builtins,
            };
            let plan = match plan_applying_in_any_commit(&self.first, &project, &request).unwrap() {
                Applying::First(plan) => plan.write_plan().clone(),
                Applying::Added(plan) => plan.write_plan().clone(),
            };
            project.write_all(&plan).unwrap();
        }
        project
    }

    /// The plan of `scope` over `project`, the library opened at the third commit; `template`
    /// is the one the request names.
    pub fn plan(
        &self,
        project: &MemoryProject,
        template: &str,
        scope: UpdateScope,
    ) -> Result<UpdatePlan, UpdateError> {
        let (project_builtins, values) = (builtins(), BTreeMap::new());
        let request = UpdateRequest {
            template,
            source: "local",
            commit: &self.commits[2],
            values: &values,
            project: &project_builtins,
        };
        plan_scoped_update(
            self.library(),
            project,
            &ScopedUpdate::plain(request, scope),
        )
    }

    /// `project` after `scope` was planned and written.
    pub fn updated(
        &self,
        mut project: MemoryProject,
        template: &str,
        scope: UpdateScope,
    ) -> MemoryProject {
        let plan = self.plan(&project, template, scope).unwrap();
        project.write_all(plan.write_plan()).unwrap();
        project
    }

    pub fn release_pin(&self, version: &str, commit: usize) -> TemplatePin {
        version_pin(version, &self.commits[commit])
    }
}

pub fn only(to: UpdateTo) -> UpdateScope {
    UpdateScope::Only(to)
}

pub fn pins(history: &History) -> Vec<(&str, &TemplatePin)> {
    let templates = history.templates.iter();
    templates.map(|t| (t.name.as_str(), &t.pin)).collect()
}
