//! `ctxm unapply` on a project whose own part reads a variable only a template's default fills
//! (REQ-011 §3): the part stays as it was rendered, from the defaults the lock keeps; a project
//! locked by ctxm 0.7, whose lock keeps none, is refused as before until an update records them.
//! Each refusal names the own part where the project keeps it, the variable and a way out.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::draft_sandbox::{
    applied_own_part_reading_a_default, ok, refused, LOCK_FILE, OWN_CLAUDE_MD, OWN_PART_RENDERED,
};

/// The lock ctxm 0.7 wrote for `applied_own_part_reading_a_default`, word for word: format 6,
/// which keeps no template defaults.
const LOCK_OF_0_7: &str = r#"version = 6

[values]

[[templates]]
name = "engine"
source = "local"
commit = "{commit}"

[[files]]
path = "CLAUDE.md"
templates = ["engine", "."]
merge_type = "markdown-merge"
executable = false
base = true
base_executable = false
"#;

/// The owner's file with the own part on it and the template's section taken out.
fn own_part_kept() -> String {
    format!("{OWN_CLAUDE_MD}\n{OWN_PART_RENDERED}")
}

/// `applied_own_part_reading_a_default` as ctxm 0.7 left it: the rest of `.ctxm/` is 0.7's too.
fn locked_by_0_7() -> ApplySandbox {
    let (sandbox, commit) = applied_own_part_reading_a_default();
    let lock = LOCK_OF_0_7.replace("{commit}", &commit);
    sandbox.project_file(LOCK_FILE, lock.as_bytes());
    sandbox
}

/// catches: unapplying every template refuses, or changes, an own part whose variable only a
/// template's default fills (REQ-011 acceptance 3), or leaves something of ctxm behind.
#[test]
fn an_own_part_reading_a_template_default_survives_unapplying_everything() {
    let (sandbox, _) = applied_own_part_reading_a_default();

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), own_part_kept());
    assert!(!sandbox.project().join(".ctxm").exists());
}

/// catches: the identifier of an unapply plan stops covering the kept defaults, so `--yes`
/// writes an own part the dry run did not show.
#[test]
fn the_identifier_of_a_dry_run_is_refused_once_the_kept_default_differs() {
    let (sandbox, _) = applied_own_part_reading_a_default();
    let identifier = identifier_of(&sandbox.run(&["unapply", "--dry-run"]));
    let lock = sandbox.read(LOCK_FILE);
    let other = lock.replace("engine = \"godot\"", "engine = \"unity\"");
    assert_ne!(other, lock);
    sandbox.project_file(LOCK_FILE, other.as_bytes());

    let message = refused(&sandbox, &["unapply", "--yes", &identifier]);

    assert!(message.contains("nothing was written"), "{message}");
}

/// catches: a lock that keeps no defaults (ctxm 0.7's) is unapplied with the variable left out
/// or empty, or the refusal writes something, or stops naming the way out.
#[test]
fn a_project_locked_by_0_7_is_refused_as_before_and_told_to_update_first() {
    let sandbox = locked_by_0_7();

    let message = refused(&sandbox, &["unapply"]);

    assert!(message.contains("undefined value"), "{message}");
    assert!(message.contains("run `ctxm update` first"), "{message}");
}

/// catches: an update of a project locked by 0.7 counts as up to date and never records the
/// defaults, so its own part could not leave ctxm at all.
#[test]
fn an_update_records_the_defaults_so_a_project_locked_by_0_7_can_be_unapplied() {
    let sandbox = locked_by_0_7();
    let identifier = identifier_of(&sandbox.run(&["update", "--dry-run"]));
    ok(&sandbox, &["update", "--yes", &identifier]);

    let output = sandbox.answering("y\n", &["unapply"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(sandbox.read("CLAUDE.md"), own_part_kept());
    assert!(!sandbox.project().join(".ctxm").exists());
}

/// Where the advice for a project locked by 0.7 points when the update cannot run.
const TEMPLATES_BACK: &str = "bring back any the library no longer holds, or point ctxm at \
    the library that does (`ctxm config library <path>`)";

/// The refusal names the own part where the applied project keeps it, not in the draft's
/// folder, which it no longer has, and the variable the user must give a value.
fn assert_names_the_own_part_and_variable(message: &str) {
    assert!(
        message.contains("fragment `.ctxm/own/CLAUDE.md`, line 3"),
        "{message}"
    );
    assert!(!message.contains(".ctxm/draft/own"), "{message}");
    assert!(message.contains("`engine`"), "{message}");
}

/// catches: with the template gone from the library, the refusal still only says to run `ctxm
/// update`, which fails on the missing template, so its advice loops (T-2 defect 1).
#[test]
fn a_project_locked_by_0_7_whose_template_is_gone_is_told_how_to_get_it_back() {
    let sandbox = locked_by_0_7();
    sandbox
        .library
        .remove("local/templates/engine/template.toml");
    sandbox.commit();

    let message = refused(&sandbox, &["unapply"]);

    assert_names_the_own_part_and_variable(&message);
    assert!(message.contains("run `ctxm update` first"), "{message}");
    assert!(message.contains(TEMPLATES_BACK), "{message}");
}

/// catches: with no library configured, the refusal's advice loops as in T-2 defect 1, or the
/// unapply writes something.
#[test]
fn a_project_locked_by_0_7_with_no_library_is_told_how_to_get_its_templates_back() {
    let sandbox = locked_by_0_7();
    let before = sandbox.snapshot();

    let output = sandbox.run_without_library(&["unapply"]);

    assert_eq!(exit_code(&output), 1, "{}", stderr_of(&output));
    assert_eq!(sandbox.snapshot(), before);
    assert!(
        stderr_of(&output).contains(TEMPLATES_BACK),
        "{}",
        stderr_of(&output)
    );
}

/// `applied_own_part_reading_a_default` with template `notes` added: it writes CLAUDE.md too
/// and declares no variable, so once `engine` is out nothing fills the own part's.
fn beside_notes() -> ApplySandbox {
    let (sandbox, _) = applied_own_part_reading_a_default();
    let notes = "[[entry]]\nfragment = \"notes.md\"\ntarget = \"CLAUDE.md\"\n\
        merge-type = \"markdown-merge\"\n";
    sandbox.template("notes", notes);
    sandbox.fragment("notes.md", b"# Notes\n\nFrom notes.\n");
    sandbox.commit();
    let added = sandbox.answering("y\n", &["apply", "notes"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    sandbox
}

/// catches: taking out the template whose default the own part reads, with another template
/// staying, is refused with a bare render error that names neither the variable nor a way out
/// (T-2 defect 2).
#[test]
fn taking_out_the_template_whose_default_an_own_part_reads_names_the_variable_and_a_way_out() {
    let sandbox = beside_notes();

    let message = refused(&sandbox, &["unapply", "--template", "engine"]);

    assert_names_the_own_part_and_variable(&message);
    assert!(
        message.contains("once template `engine` is out"),
        "{message}"
    );
    assert!(
        message.contains("`ctxm draft set-var <name>=<value>`"),
        "{message}"
    );
}

/// catches: the way out the refusal names does not lead to the template being taken out with
/// the own part kept as rendered.
#[test]
fn a_value_set_on_a_draft_lets_the_template_whose_default_an_own_part_reads_leave() {
    let sandbox = beside_notes();
    ok(&sandbox, &["draft", "set-var", "engine=godot"]);
    let applied = sandbox.answering("y\n", &["apply"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));

    let output = sandbox.answering("y\n", &["unapply", "--template", "engine"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert!(sandbox.read("CLAUDE.md").ends_with(OWN_PART_RENDERED));
}
