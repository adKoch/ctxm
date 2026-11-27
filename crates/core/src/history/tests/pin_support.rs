//! Test support for pins, shared by every core test module that needs a template pinned to a
//! version: the pin itself, and a project whose lock records it, as a later ctxm or a hand edit
//! leaves it.

use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, render_lock, TemplatePin, LOCK_PATH};
use crate::library::tests::version_support::version;

/// A version pin the test knows is valid.
pub fn version_pin(version_text: &str, commit: &str) -> TemplatePin {
    TemplatePin::Version {
        version: version(version_text),
        commit: commit.to_string(),
    }
}

/// `project` with `template` pinned by `pin` in its lock, everything else as it was.
pub fn repinned(project: MemoryProject, template: &str, pin: TemplatePin) -> MemoryProject {
    let mut history = load_history(&project).unwrap().expect("a managed project");
    let applied = history.templates.iter_mut().find(|t| t.name == template);
    applied.expect("an applied template").pin = pin;
    project.with_file(LOCK_PATH, &render_lock(&history).unwrap())
}
