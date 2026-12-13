//! REQ-011 §3: an own part rendering a variable only a template's default fills stays as it was
//! rendered when every template leaves. The lock keeps the defaults (`own_layer_defaults`), so
//! the library is not read.

use super::super::taking_out::setup::builtins;
use super::super::{history_paths, unapplying, write};
use super::setup::unapplied;
use crate::apply::ApplyError;
use crate::draft::{compose_draft, plan_draft, Draft, DraftInstance, OwnFragment, PreviewRequest};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::{load_history, ProjectFiles, LOCK_PATH};
use crate::library::tests::memory_store::MemoryStore;
use crate::library::Library;
use crate::unapply::{UnapplyError, UnapplyRequest};
use crate::update::{plan_update, UpdateRequest};
use crate::MergeType;

const OWN_PART: &[u8] = b"# Project\n\nBuilt with {{ engine }}.\n";

/// Template `a` declaring `engine`, with a section of its own for CLAUDE.md.
fn library(engine: &str) -> MemoryStore {
    let template = format!(
        "[variables]\nengine = \"{engine}\"\n\n[[entry]]\nfragment = \"a.md\"\n\
         target = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n"
    );
    MemoryStore::default()
        .with_template("a", &template)
        .with_fragment_bytes("a.md", b"# A\n\nFrom a.\n")
}

/// A draft of `a` with an own part of CLAUDE.md reading `engine`, and no value for it.
fn draft_reading_the_default() -> Draft {
    Draft {
        instances: vec![DraftInstance::plain("a", None)],
        values: Default::default(),
        commit: "c1c1".to_string(),
        own: vec![OwnFragment {
            target: "CLAUDE.md".to_string(),
            merge_type: Some(MergeType::MarkdownMerge),
            render: true,
            content: OWN_PART.to_vec(),
        }],
    }
}

/// The owner's CLAUDE.md with `draft_reading_the_default` applied from a library whose `a`
/// declares `engine = "godot"`.
fn applied() -> MemoryProject {
    let mut project = MemoryProject::default().with_file("CLAUDE.md", "# Mine\n\nMy notes.\n");
    let draft = draft_reading_the_default();
    let stored = compose_draft(&project, &draft).unwrap();
    project.write_all(&stored).unwrap();
    let project_builtins = builtins();
    let request = PreviewRequest {
        draft: &draft,
        source: "local",
        commit: "c1c1",
        project: &project_builtins,
    };
    let plan = plan_draft(Library::of(&library("godot")), &project, &request).unwrap();
    project.write_all(plan.plan().write_plan()).unwrap();
    project
}

/// `project` updated to a library whose `a` declares `engine`.
fn updated(mut project: MemoryProject, engine: &str) -> MemoryProject {
    let (project_builtins, no_values) = (builtins(), Default::default());
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit: "c2c2",
        values: &no_values,
        project: &project_builtins,
    };
    let plan = plan_update(Library::of(&library(engine)), &project, &request).unwrap();
    project.write_all(plan.write_plan()).unwrap();
    project
}

/// `applied` as ctxm 0.7 left it: lock format 6, which keeps no defaults.
fn applied_by_0_7() -> MemoryProject {
    let mut project = applied();
    let lock = project.text(LOCK_PATH).unwrap();
    let ctxm_line = format!("ctxm_version = \"{}\"\n", env!("CARGO_PKG_VERSION"));
    let older = lock
        .replace("version = 9", "version = 6")
        .replace(&ctxm_line, "")
        .replace("[defaults]\nengine = \"godot\"\n\n", "");
    assert!(!older.contains("defaults"), "{older}");
    write(&mut project, LOCK_PATH, older.as_bytes(), false);
    project
}

/// catches: the unapply of every template renders the own parts without the templates' defaults
/// and refuses (0.7's limit), or a plan stops recording them in the lock.
#[test]
fn an_own_part_reading_a_template_default_stays_as_rendered() {
    let mut project = applied();

    unapplied(&mut project, UnapplyRequest::Everything);

    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# Mine\n\nMy notes.\n\n# Project\n\nBuilt with godot.\n"
    );
    assert_eq!(history_paths(&project), Vec::<&str>::new());
}

/// catches: only the apply records the defaults, so after an update that changed one the
/// unapply writes the old default back into the own part.
#[test]
fn the_default_an_update_brought_is_the_one_kept() {
    let mut project = updated(applied(), "unity");

    unapplied(&mut project, UnapplyRequest::Everything);

    assert_eq!(
        project.text("CLAUDE.md").unwrap(),
        "# Mine\n\nMy notes.\n\n# Project\n\nBuilt with unity.\n"
    );
}

/// catches: a lock without kept defaults (ctxm 0.7's) is unapplied with the variable rendered
/// as empty text, or anything is planned, instead of the refusal 0.7 gave; or the refusal stops
/// saying that an update records the defaults.
#[test]
fn a_lock_from_0_7_without_the_default_is_refused_as_before_and_says_what_to_do() {
    let project = applied_by_0_7();

    let error = unapplying(&project, UnapplyRequest::Everything).unwrap_err();

    assert!(
        matches!(
            error,
            UnapplyError::OwnPartUnrendered(ApplyError::Render(_))
        ),
        "{error:?}"
    );
    assert!(error.to_string().contains("run `ctxm update` first"));
}

/// The plan of updating every template of `project` to the commit it is at (`update --all`, and
/// what the API's `getIncoming` plans), and whether it is up to date.
fn up_to_date_at_c1(project: &MemoryProject) -> (bool, crate::update::UpdatePlan) {
    let (project_builtins, no_values) = (builtins(), Default::default());
    let request = UpdateRequest {
        template: "a",
        source: "local",
        commit: "c1c1",
        values: &no_values,
        project: &project_builtins,
    };
    let plan = plan_update(Library::of(&library("godot")), project, &request).unwrap();
    let before = load_history(project).unwrap().unwrap();
    (plan.is_up_to_date(&before), plan)
}

/// catches: the update a lock from 0.7 is advised to run called up to date, so the table of
/// defaults is never written and the unapply stays refused; or still called not up to date
/// after the table is written, so it asks again for ever.
#[test]
fn the_update_a_lock_from_0_7_is_advised_is_not_up_to_date_once() {
    let mut project = applied_by_0_7();

    let (first, plan) = up_to_date_at_c1(&project);
    project.write_all(plan.write_plan()).unwrap();
    let (second, _) = up_to_date_at_c1(&project);

    assert_eq!((first, second), (false, true));
}
