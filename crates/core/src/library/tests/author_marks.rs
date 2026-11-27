//! Code marks of a planned template (TSK-081, ADR-008 §2, ADR-019 §4): marked as an apply marks.

use super::author_support::{executable, file, kept, request, written};
use super::memory_store::MemoryStore;
use crate::apply::{risks_of, CodeRisk};
use crate::library::Library;
use crate::library::{plan_new_template, plan_template_edit, AuthoredEntry};

fn marks_of(entry: AuthoredEntry) -> Vec<CodeRisk> {
    let plan = plan_new_template(
        Library::of(&MemoryStore::default()),
        &request("notes", vec![entry]),
    )
    .unwrap();
    plan.entries[0].risks.clone()
}

#[test]
fn files_that_can_run_code_are_marked_with_their_reason() {
    let cases = [
        (
            file(".claude/settings.json", None, written("s.json", "{}")),
            CodeRisk::ClaudeSettings,
        ),
        (
            file(".mcp.json", None, written("mcp.json", "{}")),
            CodeRisk::McpServers,
        ),
        (
            file(".envrc", None, written("envrc", "use flake")),
            CodeRisk::Envrc,
        ),
        (
            file("tool", None, executable("tool", "x")),
            CodeRisk::Executable,
        ),
        (
            file(".claude/hooks/h.sh", None, written("h.sh", "#!/bin/sh\n")),
            CodeRisk::Script,
        ),
    ];
    for (entry, risk) in cases {
        assert_eq!(marks_of(entry), [risk]);
    }
}

#[test]
fn a_plain_file_carries_no_mark() {
    let plain = file("CLAUDE.md", None, written("CLAUDE.md", "# notes\n"));

    assert!(marks_of(plain).is_empty());
}

#[test]
fn a_mark_is_the_one_an_apply_gives() {
    let hook = file(
        ".claude/settings.local.json",
        None,
        executable("h", "#!/bin/sh\n"),
    );

    assert_eq!(
        marks_of(hook),
        risks_of(".claude/settings.local.json", b"#!/bin/sh\n", true)
    );
}

#[test]
fn a_kept_fragment_is_marked_from_the_library() {
    let own = "[[entry]]\nfragment = \"notes/run\"\ntarget = \"run\"\n";
    let store = MemoryStore::default()
        .with_template("notes", own)
        .with_fragment_bytes("notes/run", b"#!/bin/sh\n")
        .with_executable("notes/run");
    let edit = request("notes", vec![file("run", None, kept("notes/run"))]);

    let plan = plan_template_edit(Library::of(&store), &edit).unwrap();

    assert_eq!(
        plan.entries[0].risks,
        [CodeRisk::Executable, CodeRisk::Script]
    );
    assert_eq!(plan.code_running_entries(), 1);
}

#[test]
fn a_kept_directory_is_marked_by_the_files_it_lands() {
    let own = "[[entry]]\nfragment = \"notes/skill\"\ntarget = \".claude\"\n";
    let store = MemoryStore::default()
        .with_template("notes", own)
        .with_directory("notes/skill")
        .with_fragment_bytes("notes/skill/settings.json", b"{}")
        .with_fragment_bytes("notes/skill/README.md", b"read me");
    let edit = request("notes", vec![file(".claude", None, kept("notes/skill"))]);

    let plan = plan_template_edit(Library::of(&store), &edit).unwrap();

    assert_eq!(plan.entries[0].risks, [CodeRisk::ClaudeSettings]);
}

#[test]
fn a_file_written_below_a_kept_directory_marks_the_directory_entry_too() {
    let own = "[[entry]]\nfragment = \"t/dir\"\ntarget = \".claude/hooks\"\n";
    let store = MemoryStore::default()
        .with_template("t", own)
        .with_directory("t/dir")
        .with_fragment_bytes("t/dir/README.md", b"read me");
    let edit = request(
        "t",
        vec![
            file(".claude/hooks", None, kept("t/dir")),
            file("notes/x", None, executable("dir/x", "#!/bin/sh\n")),
        ],
    );

    let plan = plan_template_edit(Library::of(&store), &edit).unwrap();

    let both = [CodeRisk::Executable, CodeRisk::Script];
    assert_eq!(plan.entries[0].risks, both);
    assert_eq!(plan.entries[1].risks, both);
}
