//! The code marks of a release's review (ADR-008, `.claude/rules/network-security.md` 10): a
//! fragment file's are the union over every entry that lands it, `template.toml`'s those of the
//! entries it adds or changes only, and a folder fragment's files are marked one by one.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::release_support::plan_on;
use crate::apply::CodeRisk;
use crate::library::{CodeMark, ReleasePlan, TemplateFile};

fn mark(target: &str, risk: CodeRisk) -> CodeMark {
    CodeMark {
        target: target.to_string(),
        risk,
    }
}

/// The marks the plan gives the reviewed `file`.
fn marks(plan: &ReleasePlan, file: &TemplateFile) -> Vec<CodeMark> {
    let reviewed = plan.review().iter().find(|reviewed| &reviewed.file == file);
    reviewed.expect("a reviewed file").marks.clone()
}

fn fragment(path: &str) -> TemplateFile {
    TemplateFile::Fragment(path.to_string())
}

// catches: a fragment file landed by two entries marked by its first landing only, so the
// marks of the second entry (`.envrc`) go missing beside those of the first (`notes/env`).
#[test]
fn a_fragment_landed_by_two_entries_carries_the_marks_of_both() {
    let manifest = "[[entry]]\nfragment = \"kit/env\"\ntarget = \"notes/env\"\n\n\
                    [[entry]]\nfragment = \"kit/env\"\ntarget = \".envrc\"\n";
    let store = MemoryStore::default()
        .with_template("kit", manifest)
        .with_fragment_bytes("kit/env", b"export A=1\n")
        .with_executable("kit/env");

    let plan = plan_on(&MemoryLibrary::new(store), "kit", "1.0").unwrap();

    let both = vec![
        mark("notes/env", CodeRisk::Executable),
        mark(".envrc", CodeRisk::Executable),
        mark(".envrc", CodeRisk::Envrc),
    ];
    assert_eq!(marks(&plan, &fragment("kit/env")), both);
}

// catches: `template.toml` given the marks of every entry, so an unchanged `.envrc` entry is
// marked again beside the new one, and the count of changes that can run code says nothing.
#[test]
fn template_toml_carries_only_the_marks_of_the_entries_it_adds() {
    let envrc = "[[entry]]\nfragment = \"kit/env\"\ntarget = \".envrc\"\n";
    let at_1_0 = MemoryStore::default()
        .with_template("kit", envrc)
        .with_fragment_bytes("kit/env", b"export A=1\n");
    let script = "\n[[entry]]\nfragment = \"kit/run\"\ntarget = \"tools/run\"\n";
    let now = at_1_0
        .clone()
        .with_template("kit", &format!("{envrc}{script}"))
        .with_fragment_bytes("kit/run", b"#!/bin/sh\n");
    let library = MemoryLibrary::new(at_1_0)
        .with_release("kit", "1.0", 100)
        .with_commit(now);

    let plan = plan_on(&library, "kit", "1.1").unwrap();

    let script = vec![mark("tools/run", CodeRisk::Script)];
    assert_eq!(marks(&plan, &TemplateFile::Manifest), script);
    assert_eq!(marks(&plan, &fragment("kit/run")), script);
}

// catches: a folder fragment marked as a whole, at its target, or not at all, instead of each
// file below it at the project path it lands at.
#[test]
fn a_folder_fragment_is_marked_file_by_file() {
    let store = MemoryStore::default()
        .with_template(
            "kit",
            "[[entry]]\nfragment = \"kit/bin\"\ntarget = \"tools\"\n",
        )
        .with_directory("kit/bin")
        .with_fragment_bytes("kit/bin/notes.md", b"Notes.\n")
        .with_fragment_bytes("kit/bin/run", b"#!/bin/sh\n");

    let plan = plan_on(&MemoryLibrary::new(store), "kit", "1.0").unwrap();

    let script = vec![mark("tools/run", CodeRisk::Script)];
    assert_eq!(marks(&plan, &fragment("kit/bin/run")), script);
    assert_eq!(marks(&plan, &fragment("kit/bin/notes.md")), []);
    assert_eq!(plan.code_running_changes(), 2);
}
