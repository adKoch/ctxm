//! REQ-011 §3 with pins (REQ-010 §2.6): taking out the template whose default an own part reads
//! is refused, and the refusal gives the default that keeps the text, read at the leaving
//! template's own pin, not at the pin of the templates left.

use super::super::taking_out::setup::builtins;
use crate::draft::{compose_draft, plan_draft, Draft, DraftInstance, OwnFragment, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::repinned;
use crate::history::{ProjectFiles, TemplatePin};
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::Library;
use crate::unapply::{plan_unapplying, TakeOut, UnapplyError};
use crate::MergeType;

/// Template `engine` declaring `engine` with `default`, and `notes`, declaring no variable; both
/// write a section of CLAUDE.md.
fn library(default: &str) -> MemoryStore {
    let section = |fragment: &str| {
        format!(
            "[[entry]]\nfragment = \"{fragment}\"\ntarget = \"CLAUDE.md\"\n\
             merge-type = \"markdown-merge\"\n"
        )
    };
    let engine = format!(
        "[variables]\nengine = \"{default}\"\n\n{}",
        section("engine.md")
    );
    MemoryStore::default()
        .with_template("engine", &engine)
        .with_template("notes", &section("notes.md"))
        .with_fragment_bytes("engine.md", b"# Engine\n\nFrom engine.\n")
        .with_fragment_bytes("notes.md", b"# Notes\n\nFrom notes.\n")
}

/// The owner's CLAUDE.md with a draft of `engine` and `notes` applied from `library(default)`,
/// its own part reading `engine` and the project setting no value for it.
fn applied(default: &str) -> MemoryProject {
    let mut project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let draft = Draft {
        instances: vec![
            DraftInstance::plain("engine", None),
            DraftInstance::plain("notes", None),
        ],
        values: Default::default(),
        commit: "c1c1".to_string(),
        own: vec![OwnFragment {
            target: "CLAUDE.md".to_string(),
            merge_type: Some(MergeType::MarkdownMerge),
            render: true,
            content: b"# Project\n\nBuilt with {{ engine }}.\n".to_vec(),
        }],
    };
    project
        .write_all(&compose_draft(&project, &draft).unwrap())
        .unwrap();
    let project_builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1c1",
        project: &project_builtins,
    };
    let plan = plan_draft(Library::of(&library(default)), &project, &request).unwrap();
    project.write_all(plan.plan().write_plan()).unwrap();
    project
}

/// catches: the refusal of taking out a template whose default an own part reads gives the
/// default as the template is at the pin of the templates left, so a user who keeps that value
/// changes their own part's text.
#[test]
fn the_default_the_refusal_gives_is_read_at_the_leaving_templates_own_pin() {
    let at_godot = MemoryLibrary::new(library("godot"));
    let godot_commit = at_godot.commit();
    let releases = at_godot.with_commit(library("unity"));
    let pinned = repinned(
        applied("godot"),
        "engine",
        TemplatePin::Commit(godot_commit),
    );
    let project = repinned(pinned, "notes", TemplatePin::Commit(releases.commit()));
    let (now, project_builtins) = (library("unity"), builtins());
    let library = Library {
        store: &now,
        releases: &releases,
    };
    let request = TakeOut::plain("engine", &project_builtins);

    let error = plan_unapplying(library, &project, &request).unwrap_err();

    let UnapplyError::DefaultLeaves { defaults, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(
        defaults,
        &[("engine".to_string(), "godot".to_string())].into()
    );
}
