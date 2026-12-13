//! Multi-instance apply, per-instance flattening, shared-target deduplication, differing-target
//! merge with per-instance attribution, scoped update, and scoped unapply (REQ-014 §3).

use std::collections::BTreeMap;

use crate::apply::{plan_applying_to, ApplyError, ApplyRequest, Applying, LineMark, PinnedApply};
use crate::draft::{preview_draft, start_draft, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles};
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::Library;
use crate::rendering::ProjectBuiltins;
use crate::unapply::{plan_unapplying, TakeOut, UnapplyError, Unapplying};
use crate::update::{
    plan_scoped_update, ScopedUpdate, UpdateError, UpdateRequest, UpdateScope, UpdateTo,
};

const AGENT_TEMPLATE: &str = r#"
[template]
format = 2

[variables]
rules_file = "RULES.md"
role = "default"

[[entry]]
fragment = "rules.md"
target = "{{ rules_file }}"
merge-type = "replace"
render = true

[[entry]]
fragment = "gitignore"
target = ".gitignore"
merge-type = "append-unique"

[[entry]]
fragment = "notes.md"
target = "NOTES.md"
merge-type = "markdown-merge"
render = true
"#;

fn agent_store() -> MemoryStore {
    MemoryStore::default()
        .with_template("agent", AGENT_TEMPLATE)
        .with_fragment_bytes("rules.md", b"# {{ rules_file }}\nRole: {{ role }}\n")
        .with_fragment_bytes("gitignore", b"ctxm/tmp/\n")
        .with_fragment_bytes(
            "notes.md",
            b"# {{ rules_file }}\n\nFrom {{ rules_file }}.\n",
        )
        .with_preset("claude", "[variables]\nrules_file = \"CLAUDE.md\"\n")
        .with_preset("antigravity", "[variables]\nrules_file = \"AGENTS.md\"\n")
}

fn builtins() -> ProjectBuiltins {
    ProjectBuiltins {
        name: "demo".to_string(),
        path: "/work/demo".to_string(),
    }
}

fn apply_instance(
    store: &MemoryStore,
    releases: &MemoryLibrary,
    (project, presets, instance_values): (&mut MemoryProject, &[&str], &[(&str, &str)]),
) -> Result<Applying, ApplyError> {
    let (project_builtins, empty_values) = (builtins(), BTreeMap::new());
    let commit = releases.commit();
    let request = ApplyRequest {
        template: "agent",
        source: "local",
        commit: &commit,
        values: &empty_values,
        project: &project_builtins,
    };
    let pinned = PinnedApply {
        request,
        to: UpdateTo::Commit(commit.clone()),
        presets: presets.iter().map(|s| s.to_string()).collect(),
        instance_values: instance_values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    };
    let library = Library { store, releases };
    let applying = plan_applying_to(library, project, &pinned)?;
    match &applying {
        Applying::First(plan) => project.write_all(plan.write_plan()).unwrap(),
        Applying::Added(plan) => project.write_all(plan.write_plan()).unwrap(),
    }
    Ok(applying)
}

// catches: second preset instance dropped by diamond deduplication, identical shared target
// duplicated, differing shared target losing per-instance attribution, or duplicate `(template,
// presets)` apply not refused.
#[test]
fn two_preset_instances_deduplicate_identical_and_merge_differing_shared_targets() {
    let store = agent_store();
    let releases = MemoryLibrary::new(store.clone());
    let mut project = MemoryProject::default();

    apply_instance(
        &store,
        &releases,
        (&mut project, &["claude"], &[("role", "lead")]),
    )
    .unwrap();
    apply_instance(
        &store,
        &releases,
        (&mut project, &["antigravity"], &[("role", "worker")]),
    )
    .unwrap();

    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# CLAUDE.md\nRole: lead\n"
    );
    assert_eq!(
        project.text("AGENTS.md").unwrap(),
        "# AGENTS.md\nRole: worker\n"
    );
    assert_eq!(project.text(".gitignore").unwrap(), "ctxm/tmp/\n");

    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(
        history.file(".gitignore").unwrap().templates,
        ["agent(claude)", "agent(antigravity)"]
    );
    assert_eq!(
        history.file("NOTES.md").unwrap().templates,
        ["agent(claude)", "agent(antigravity)"]
    );

    let duplicate =
        apply_instance(&store, &releases, (&mut project, &["claude"], &[])).unwrap_err();
    assert_eq!(
        duplicate,
        ApplyError::AlreadyApplied("agent(claude)".to_string())
    );

    let draft = start_draft(&project, &releases.commit()).unwrap();
    let project_builtins = builtins();
    let commit = releases.commit();
    let preview = preview_draft(
        Library {
            store: &store,
            releases: &releases,
        },
        &project,
        &PreviewRequest {
            draft: &draft,
            source: "local",
            commit: &commit,
            project: &project_builtins,
        },
    )
    .unwrap();
    let notes = preview.file("NOTES.md").unwrap();
    assert!(notes
        .marks
        .contains(&LineMark::Layer("agent(claude)".to_string())));
    assert!(notes
        .marks
        .contains(&LineMark::Layer("agent(antigravity)".to_string())));
}

// catches: scoped update affecting sibling instances, unapplying one instance removing a shared
// file still owned by another instance, or bare-name update/unapply failing to report ambiguity.
#[test]
fn scoped_update_and_unapply_isolate_instances_and_refuse_ambiguous_bare_names() {
    let store = agent_store();
    let releases = MemoryLibrary::new(store.clone());
    let mut project = MemoryProject::default();
    apply_instance(
        &store,
        &releases,
        (&mut project, &["claude"], &[("role", "v1")]),
    )
    .unwrap();
    apply_instance(
        &store,
        &releases,
        (&mut project, &["antigravity"], &[("role", "keep")]),
    )
    .unwrap();

    let library = Library {
        store: &store,
        releases: &releases,
    };
    let (project_builtins, empty, commit) = (builtins(), BTreeMap::new(), releases.commit());
    let req = UpdateRequest {
        template: "agent",
        source: "local",
        commit: &commit,
        values: &empty,
        project: &project_builtins,
    };

    let bare_update = plan_scoped_update(
        library,
        &project,
        &ScopedUpdate::plain(req, UpdateScope::Only(UpdateTo::Commit(commit.clone()))),
    )
    .unwrap_err();
    assert!(matches!(bare_update, UpdateError::Ambiguous(_)));

    let scoped = ScopedUpdate {
        request: req,
        scope: UpdateScope::Only(UpdateTo::Commit(commit.clone())),
        presets: vec!["claude".to_string()],
        instance_values: [("role".to_string(), "v2".to_string())].into(),
    };
    let updated = plan_scoped_update(library, &project, &scoped).unwrap();
    project.write_all(updated.write_plan()).unwrap();
    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# CLAUDE.md\nRole: v2\n"
    );
    assert_eq!(
        project.text("AGENTS.md").unwrap(),
        "# AGENTS.md\nRole: keep\n"
    );

    let bare_unapply = plan_unapplying(
        library,
        &project,
        &TakeOut::plain("agent", &project_builtins),
    )
    .unwrap_err();
    assert!(matches!(bare_unapply, UnapplyError::Ambiguous(_)));

    let claude_presets = ["claude".to_string()];
    let Unapplying::Others(taken) = plan_unapplying(
        library,
        &project,
        &TakeOut {
            template: "agent",
            presets: &claude_presets,
            project: &project_builtins,
        },
    )
    .unwrap() else {
        panic!("expected Others");
    };
    project.write_all(taken.write_plan()).unwrap();
    assert_eq!(project.text("CLAUDE.md"), None);
    assert_eq!(
        project.text("AGENTS.md").unwrap(),
        "# AGENTS.md\nRole: keep\n"
    );
    assert_eq!(project.text(".gitignore").unwrap(), "ctxm/tmp/\n");
    let history = load_history(&project).unwrap().unwrap();
    assert_eq!(
        history.file(".gitignore").unwrap().templates,
        ["agent(antigravity)"]
    );
}

// catches: diamond inside one instance not deduplicated while two instances of the same template
// must both survive.
#[test]
fn diamond_deduplicates_within_one_instance_while_two_instances_both_survive() {
    let store = MemoryStore::default()
        .with_template(
            "root",
            "[template]\nformat = 2\n[[entry]]\nlink = \"a\"\n[[entry]]\nlink = \"b\"\n",
        )
        .with_template("a", "[[entry]]\nlink = \"shared\"\n")
        .with_template("b", "[[entry]]\nlink = \"shared\"\n")
        .with_template(
            "shared",
            "[template]\nformat = 2\n[[entry]]\nfragment = \"s.md\"\ntarget = \"{{ out }}\"\nmerge-type = \"append\"\nrender = true\n",
        )
        .with_fragment_bytes("s.md", b"line\n")
        .with_preset("one", "[variables]\nout = \"one.txt\"\n")
        .with_preset("two", "[variables]\nout = \"two.txt\"\n");
    let releases = MemoryLibrary::new(store.clone());
    let mut project = MemoryProject::default();
    let (project_builtins, empty, commit) = (builtins(), BTreeMap::new(), releases.commit());
    for preset in ["one", "two"] {
        let pinned = PinnedApply {
            request: ApplyRequest {
                template: "root",
                source: "local",
                commit: &commit,
                values: &empty,
                project: &project_builtins,
            },
            to: UpdateTo::Commit(commit.clone()),
            presets: vec![preset.to_string()],
            instance_values: BTreeMap::new(),
        };
        let applying = plan_applying_to(
            Library {
                store: &store,
                releases: &releases,
            },
            &project,
            &pinned,
        )
        .unwrap();
        match applying {
            Applying::First(plan) => project.write_all(plan.write_plan()).unwrap(),
            Applying::Added(plan) => project.write_all(plan.write_plan()).unwrap(),
        }
    }

    assert_eq!(project.text("one.txt").unwrap(), "line\n");
    assert_eq!(project.text("two.txt").unwrap(), "line\n");
}
