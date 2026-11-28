//! The `clash` records keep the order `docs/cli.md` names for every review's records (REQ-010 d;
//! behaviour `use-two-versions`): after a downgrade's `mark` records, after the `conflict` records
//! of an update with nothing to do, after every `draft-*` record of `draft show`, under the
//! `project` record of `update --all`; the records of 0.7 keep their places. Through the binary.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::{ok, snapshots};
use ctxm_e2e::two_versions::{
    two_versions_after_a_second_release, two_versions_library, two_versions_side_by_side,
    CLASH_RECORD,
};

/// The kind of every record, in order.
fn kinds(records: &str) -> Vec<&str> {
    records
        .lines()
        .filter_map(|line| line.split('\t').next())
        .collect()
}

/// The kinds with each run of one kind written once: `plan mark clash change`.
fn runs(records: &str) -> Vec<&str> {
    let mut runs = kinds(records);
    runs.dedup();
    runs
}

// catches: a `clash` record between `plan` and a downgrade's `mark`, where `docs/cli.md` puts
// the mark right after `plan`.
#[test]
fn a_downgrade_mark_stays_right_after_the_plan_record() {
    let sandbox = two_versions_after_a_second_release();
    let before = snapshots(&sandbox, sandbox.home());

    let arguments = ["--porcelain", "update", "python@1.0", "--dry-run"];
    let records = ok(&sandbox, &arguments);

    assert!(records.contains("mark\tpython\tdowngrade\n"), "{records}");
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{records}");
    let order = runs(&records);
    let at = |kind| order.iter().position(|found| *found == kind).expect(kind);
    assert_eq!(at("mark"), at("plan") + 1, "{records}");
    assert_eq!(at("clash"), at("mark") + 1, "{records}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

/// `two_versions_side_by_side` with `notes.md` from template `notes` left conflicted by an
/// update: the project's edit and the library's change meet on one line.
fn conflicted_and_up_to_date() -> ApplySandbox {
    let sandbox = two_versions_side_by_side();
    let manifest = "[[entry]]\nfragment = \"notes.md\"\ntarget = \"notes.md\"\n";
    sandbox.template("notes", manifest);
    sandbox.fragment("notes.md", b"# Notes\n\nFirst.\n");
    sandbox.commit();
    ok(&sandbox, &["apply", "notes", "--yes", &planned(&sandbox)]);
    sandbox.project_file("notes.md", b"# Notes\n\nMine.\n");
    sandbox.fragment("notes.md", b"# Notes\n\nTheirs.\n");
    sandbox.commit();
    let updated = sandbox.answering("y\n", &["update"]);
    assert_eq!(exit_code(&updated), 2, "{}", stderr_of(&updated));
    sandbox
}

fn planned(sandbox: &ApplySandbox) -> String {
    let dry = ok(sandbox, &["apply", "notes", "--dry-run"]);
    let line = dry.lines().find_map(|line| line.strip_prefix("plan "));
    line.expect("a plan line").to_string()
}

// catches: a `clash` record between `up-to-date` and `conflict`, where `docs/cli.md` has the
// conflicts follow the `up-to-date` records.
#[test]
fn an_update_with_nothing_to_do_gives_its_conflicts_before_the_clash() {
    let sandbox = conflicted_and_up_to_date();
    let before = snapshots(&sandbox, sandbox.home());

    let output = sandbox.run(&["--porcelain", "update"]);

    let records = stdout_of(&output);
    assert_eq!(exit_code(&output), 2, "{}", stderr_of(&output));
    assert!(records.contains("conflict\tnotes.md\n"), "{records}");
    assert_eq!(
        runs(&records),
        ["library", "up-to-date", "conflict", "clash"]
    );
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: a `clash` record among the `draft-*` records of `draft show`, before its `draft-file`
// records, where `docs/cli.md` puts it after every `draft-*` record.
#[test]
fn draft_show_gives_the_clash_after_every_draft_record() {
    let sandbox = two_versions_library();
    for template in ["python", "godot"] {
        ok(&sandbox, &["draft", "add", template]);
    }
    let before = snapshots(&sandbox, sandbox.home());

    let records = ok(&sandbox, &["--porcelain", "draft", "show"]);

    assert!(records.contains("draft-file\t"), "{records}");
    assert_eq!(kinds(&records).last(), Some(&"clash"), "{records}");
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{records}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: `update --all --porcelain` giving a project's review without its `clash` record, or
// out of place under its `project` record.
#[test]
fn update_all_gives_the_clash_record_in_the_projects_review() {
    let sandbox = two_versions_side_by_side();
    sandbox.template(
        "docs",
        "[[entry]]\nfragment = \"docs.md\"\ntarget = \"docs.md\"\n",
    );
    sandbox.fragment("docs.md", b"Docs.\n");
    sandbox.template(
        "python",
        "[[entry]]\nlink = \"coding@2.0\"\n\n[[entry]]\nlink = \"docs\"\n",
    );
    sandbox.commit();
    let before = snapshots(&sandbox, sandbox.home());

    let arguments = ["--porcelain", "update", "--all", "python", "--dry-run"];
    let output = sandbox.answering_in(sandbox.home(), "", &arguments);

    let records = stdout_of(&output);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{records}");
    let order = runs(&records);
    let at = |kind| order.iter().position(|found| *found == kind).expect(kind);
    assert!(at("project") < at("plan"), "{records}");
    assert_eq!(at("clash"), at("plan") + 1, "{records}");
    assert!(at("clash") < at("change"), "{records}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}
