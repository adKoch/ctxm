//! Test support for plans that carry the clash warning: the two-versions library, with `godot`
//! released linking `coding@3.0`, and projects whose lock records the pins a scenario needs.
//! `python` at 1.0 links `coding@2.0`, at 1.1 `coding@3.0`: with `godot`, the first clashes.

use super::memory_files::MemoryProject;
use super::pin_support::version_pin;
use crate::history::{render_lock, AppliedTemplate, History, TemplatePin, LOCK_PATH};
use crate::library::tests::two_versions_support::{linking, TwoVersions};
use crate::library::{ClashGroup, PlanClashes};
use crate::rendering::ProjectBuiltins;

pub fn library() -> TwoVersions {
    TwoVersions::new().with_release_of("godot", &linking(&["coding@3.0"]), "1.0")
}

/// The commit the library is opened at in these scenarios: the latest.
pub fn opened(library: &TwoVersions) -> String {
    library.past.commit()
}

pub fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

/// `name` pinned to the release of `version_text`.
pub fn released(library: &TwoVersions, name: &str, version_text: &str) -> AppliedTemplate {
    let commit = library.release(name, version_text).commit;
    pinned(name, version_pin(version_text, &commit))
}

/// `name` pinned to `commit`.
pub fn at_commit(name: &str, commit: &str) -> AppliedTemplate {
    pinned(name, TemplatePin::Commit(commit.to_string()))
}

fn pinned(name: &str, pin: TemplatePin) -> AppliedTemplate {
    AppliedTemplate {
        name: name.to_string(),
        source: "local".to_string(),
        pin,
    }
}

/// A project whose lock lists `templates` in order and manages no file.
pub fn project_of(templates: Vec<AppliedTemplate>) -> MemoryProject {
    let history = History {
        templates,
        ..History::default()
    };
    MemoryProject::default().with_file(LOCK_PATH, &render_lock(&history).unwrap())
}

/// The groups of `clashes`; a scenario that expects them read fails when they were not.
pub fn read_groups(clashes: &PlanClashes) -> &[ClashGroup] {
    match clashes {
        PlanClashes::Read(groups) => groups,
        PlanClashes::Unread(error) => panic!("the clashes were not read: {error:?}"),
    }
}
