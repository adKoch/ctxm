//! Every reader of a flattened entry's fragments reads an entry a versioned link brought as at
//! that release: its bytes, its executable mark and a directory fragment's files (REQ-010 §3).
//! The library changed every one of them since `coding@2.0`; each path must give 2.0's.

use std::collections::BTreeMap;

use super::apply_at_commit::plan_first_at_any_commit;
use super::changed_since_release::{
    released_copies, released_targets, ChangedSinceRelease, ReadFile,
};
use crate::apply::ApplyRequest;
use crate::draft::{preview_draft, Draft, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::ProjectFiles;
use crate::library::{compose_copy, CopyError, CopyRequest};
use crate::rendering::ProjectBuiltins;
use crate::update::{plan_update, UpdateRequest, UpdatedFile};

const NO_VALUES: BTreeMap<String, String> = BTreeMap::new();

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

/// The project with `game`, which links `coding@2.0`, applied.
fn applied(library: &ChangedSinceRelease, project: &ProjectBuiltins) -> MemoryProject {
    let request = ApplyRequest {
        template: "game",
        source: "local",
        commit: "c1c1",
        values: &NO_VALUES,
        project,
    };
    let mut files = MemoryProject::default();
    let plan = plan_first_at_any_commit(library.library(), &files, &request).unwrap();
    files.write_all(plan.write_plan()).unwrap();
    files
}

/// The project's files, without ctxm's own folder.
fn written(project: &MemoryProject) -> Vec<ReadFile> {
    let targets = project
        .paths()
        .into_iter()
        .filter(|path| !path.starts_with(".ctxm/"));
    let read = targets.map(|path| ReadFile {
        path: path.to_string(),
        bytes: project.text(path).unwrap().into_bytes(),
        executable: project.is_executable(path),
    });
    read.collect()
}

/// What a plan leaves in each file it names.
fn planned<'a>(files: impl Iterator<Item = &'a UpdatedFile>) -> Vec<ReadFile> {
    let mut read: Vec<ReadFile> = files
        .map(|file| ReadFile {
            path: file.path.clone(),
            bytes: file.content.clone().unwrap_or_default(),
            executable: file.executable,
        })
        .collect();
    read.sort();
    read
}

// catches: an apply that reads a versioned link's fragments as the library is now, so a
// released version changes when the library is edited.
#[test]
fn applying_a_template_that_links_a_release_writes_the_released_files() {
    let (library, project) = (ChangedSinceRelease::new(), builtins());

    let files = applied(&library, &project);

    assert_eq!(written(&files), released_targets());
}

// catches: an update that reads a versioned link's fragments as the library is now.
#[test]
fn updating_reads_the_release_as_applying_does() {
    let (library, project) = (ChangedSinceRelease::new(), builtins());
    let files = applied(&library, &project);
    let request = UpdateRequest {
        template: "game",
        source: "local",
        commit: "c2c2",
        values: &NO_VALUES,
        project: &project,
    };

    let plan = plan_update(library.library(), &files, &request).unwrap();

    assert_eq!(planned(plan.files().iter()), released_targets());
}

// catches: a draft's preview, and so the plan applying it, reading a versioned link's
// fragments as the library is now.
#[test]
fn a_draft_preview_reads_the_release() {
    let (library, project) = (ChangedSinceRelease::new(), builtins());
    let draft = Draft {
        templates: vec!["game".to_string()],
        pins: Default::default(),
        values: BTreeMap::new(),
        commit: "c1c1".to_string(),
        own: Vec::new(),
    };
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1c1",
        project: &project,
    };

    let preview = preview_draft(library.library(), &MemoryProject::default(), &request).unwrap();

    let files = preview.files.iter().map(|previewed| &previewed.file);
    assert_eq!(planned(files), released_targets());
}

// catches: a copy that owns a versioned link's fragments as they are now, not as released.
#[test]
fn copying_a_template_that_links_a_release_copies_the_released_fragments() {
    let library = ChangedSinceRelease::new();
    let request = CopyRequest {
        name: "copy".to_string(),
        sources: vec!["game".to_string()],
        commit: "c1c1".to_string(),
    };

    let plan = compose_copy(library.library(), &request).unwrap();

    let mut copied: Vec<ReadFile> = plan
        .fragments
        .into_iter()
        .map(|fragment| ReadFile {
            path: fragment.path,
            bytes: fragment.bytes,
            executable: fragment.executable,
        })
        .collect();
    copied.sort();
    assert_eq!(copied, released_copies());
}

// catches: a copy that reads one fragment path at two states and keeps either content silently,
// so the copy differs from what one of the entries using it was read as.
#[test]
fn copying_one_fragment_path_read_now_and_at_a_release_with_other_bytes_is_refused() {
    let text = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"OTHER.md\"\n\
                [[entry]]\nlink = \"coding@2.0\"\n";
    let library = ChangedSinceRelease::new().with_template("both", text);
    let request = CopyRequest {
        name: "copy".to_string(),
        sources: vec!["both".to_string()],
        commit: "c1c1".to_string(),
    };

    let refused = compose_copy(library.library(), &request).unwrap_err();

    let path = "copy/coding/rule.md".to_string();
    assert_eq!(refused, CopyError::ConflictingFragment(path));
}
