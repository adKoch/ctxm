//! `ctxm draft add <template>[@<version>] [--commit <id>]` and applying the draft through the
//! binary (REQ-010 D8, A1.3, A1.4): each template of the draft is held at a pin, the printout
//! names it, and `draft show` and `apply` plan at it.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::draft_sandbox::DRAFT_FILE;
use ctxm_e2e::expected_runs::{agreed, ok};
use ctxm_e2e::released_templates::{
    commit_template, release_each, release_template, TemplateRelease, CODING_AS_ACCEPTED,
};
use ctxm_e2e::update_pins_sandbox::LOCK;

/// `coding` released as 2.1-a, 2.1-b and 2.0, and `nix` never released; returns the commit of
/// `nix`.
fn library() -> (ApplySandbox, String) {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    let nix = commit_template(&sandbox.library, "nix", "its first commit");
    (sandbox, nix)
}

/// catches: a template added with no version is held unpinned, so it follows the library.
#[test]
fn a_template_added_with_no_version_is_held_at_its_latest() {
    let (sandbox, _) = library();

    let printed = ok(&sandbox, &["draft", "add", "coding"]);

    assert!(printed.contains("  pins: coding@2.1-b"), "{printed}");
    assert!(sandbox.read(DRAFT_FILE).contains("version = \"2.1-b\""));
}

/// catches: a version or a commit named on `draft add` is dropped, or not shown in the printout.
#[test]
fn the_printout_names_each_pin() {
    let (sandbox, nix) = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);

    let printed = ok(&sandbox, &["draft", "add", "nix", "--commit", &nix]);

    let expected = format!("  pins: coding@2.0, nix (commit {nix})");
    assert!(printed.contains(&expected), "{printed}");
}

/// catches: the porcelain draft hides its pins, so a script applies another setup than it read.
#[test]
fn the_porcelain_draft_names_each_pin() {
    let (sandbox, nix) = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);

    let printed = ok(
        &sandbox,
        &["--porcelain", "draft", "add", "nix", "--commit", &nix],
    );

    let records: Vec<&str> = printed
        .lines()
        .filter(|l| l.starts_with("draft-pin\t"))
        .collect();
    assert_eq!(records.len(), 2, "{printed}");
    assert!(
        records[0].starts_with("draft-pin\tcoding\tversion\t2.0\t"),
        "{printed}"
    );
    assert_eq!(
        records[1],
        format!("draft-pin\tnix\tcommit\t\t{nix}"),
        "{printed}"
    );
}

/// catches: the draft is planned or applied at the current library, not at its pins.
#[test]
fn a_draft_with_a_named_version_previews_and_applies_at_it() {
    let (sandbox, _) = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    let newer = TemplateRelease {
        template: "coding",
        version: "3.0",
        released_at: 900,
    };
    release_template(&sandbox.library, &newer);

    let preview = ok(&sandbox, &["draft", "show"]);
    let written = agreed(&sandbox, &["apply"]);

    assert!(!preview.contains("The library changed"), "{preview}");
    assert!(written.contains("Applied the draft"), "{written}");
    assert!(sandbox.read("coding.md").contains("As of 2.0"));
    assert!(sandbox.read(LOCK).contains("version = \"2.0\""));
}

/// catches: a pin outlives its template in `draft.toml`, so a later step reads it again.
#[test]
fn taking_a_template_out_takes_its_pin_out() {
    let (sandbox, nix) = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    ok(&sandbox, &["draft", "add", "nix", "--commit", &nix]);

    let printed = ok(&sandbox, &["draft", "remove", "coding"]);

    let stored = sandbox.read(DRAFT_FILE);
    assert!(stored.contains("[pins.nix]"), "{stored}");
    assert!(!stored.contains("[pins.coding]"), "{stored}");
    assert!(!printed.contains("coding@2.0"), "{printed}");
}

/// catches: the `draft-pin` records printed before the `draft-value` records, or a kind out of
/// the documented order (`docs/cli.md`, Output).
#[test]
fn the_porcelain_draft_prints_its_pins_after_its_values() {
    let (sandbox, _) = library();
    sandbox.project_file("project.md", b"Own.\n");
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    ok(
        &sandbox,
        &["draft", "add-file", "project.md", "--target", "OWN.md"],
    );

    let printed = ok(&sandbox, &["--porcelain", "draft", "set-var", "team=wiki"]);

    let draft_kinds = printed
        .lines()
        .map(kind_of)
        .filter(|kind| kind.starts_with("draft-"));
    let kinds: Vec<&str> = draft_kinds.collect();
    let expected = ["draft-template", "draft-own", "draft-value", "draft-pin"];
    assert_eq!(kinds, expected, "{printed}");
}

fn kind_of(record: &str) -> &str {
    record.split('\t').next().unwrap_or_default()
}

/// catches: the draft's heading or written line naming only the library commit while a template
/// is held at a version, so the version hides which library state is read.
#[test]
fn applying_a_pinned_draft_names_its_pins_in_the_heading_and_the_written_line() {
    let (sandbox, nix) = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    ok(&sandbox, &["draft", "add", "nix", "--commit", &nix]);
    let pins = format!("coding@2.0, nix (commit {nix})");

    let reviewed = ok(&sandbox, &["apply", "--dry-run"]);
    let written = agreed(&sandbox, &["apply"]);

    let heading = format!("apply the draft ({pins}, source local)");
    assert!(reviewed.starts_with(&heading), "{reviewed}");
    let applied = format!("Applied the draft at {pins}: templates coding, nix;");
    assert!(written.contains(&applied), "{written}");
}
