//! The draft's reviews warn of two versions writing one entry (REQ-010 d; behaviour
//! `use-two-versions`): `draft show` (with `--out` too) and the apply of the draft, human and
//! `--porcelain`, through the binary.

use ctxm_e2e::expected_runs::{agreed, ok, snapshots};
use ctxm_e2e::two_versions::{two_versions_library, CLASH_HEADLINE, CLASH_RECORD};

fn drafted() -> ctxm_e2e::apply_sandbox::ApplySandbox {
    let sandbox = two_versions_library();
    for template in ["python", "godot"] {
        ok(&sandbox, &["draft", "add", template]);
    }
    sandbox
}

// catches: `draft show` previewing a draft without the clash its templates make, or printing it
// after the file list, or as a record among the `draft-*` records, which it follows
// (`docs/cli.md`).
#[test]
fn draft_show_warns_before_the_files_it_would_write() {
    let sandbox = drafted();
    let before = snapshots(&sandbox, sandbox.home());

    let human = ok(&sandbox, &["draft", "show"]);
    let porcelain = ok(&sandbox, &["--porcelain", "draft", "show"]);

    let (warned, files) = human
        .split_once("Applying it would write:")
        .expect("the files");
    assert_eq!(warned.matches(CLASH_HEADLINE).count(), 1, "{human}");
    assert!(!files.contains("warning:"), "{human}");
    let (records, clashes) = porcelain.rsplit_once("draft-file\t").expect("the files");
    assert_eq!(clashes.matches(CLASH_RECORD).count(), 1, "{porcelain}");
    assert!(!records.contains("clash\t"), "{porcelain}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: the apply of the draft reviewing without the clash, in a dry run, before the
// question, or in the records.
#[test]
fn applying_the_draft_warns_in_its_review() {
    let sandbox = drafted();
    let before = snapshots(&sandbox, sandbox.home());

    let human = ok(&sandbox, &["apply", "--dry-run"]);
    let porcelain = ok(&sandbox, &["--porcelain", "apply", "--dry-run"]);
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    let asked = agreed(&sandbox, &["apply"]);

    for review in [&human, &asked] {
        let (warned, files) = review.split_once(CLASH_HEADLINE).expect("the warning");
        assert!(!warned.contains("create     coding.md"), "{review}");
        assert!(files.contains("create     coding.md"), "{review}");
    }
    let (records, files) = porcelain.split_once("change\t").expect("the files");
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{porcelain}");
    assert!(!files.contains("clash\t"), "{porcelain}");
}

// catches: `draft show --out` writing the draft's result without the clash it holds, in its
// summary or its records.
#[test]
fn draft_show_out_warns_with_its_summary() {
    let sandbox = drafted();
    let (human_out, records_out) = (sandbox.home().join("human"), sandbox.home().join("records"));

    let human = ok(
        &sandbox,
        &["draft", "show", "--out", &human_out.to_string_lossy()],
    );
    let porcelain = ok(
        &sandbox,
        &[
            "--porcelain",
            "draft",
            "show",
            "--out",
            &records_out.to_string_lossy(),
        ],
    );

    assert!(human.starts_with("Wrote "), "{human}");
    assert_eq!(human.matches(CLASH_HEADLINE).count(), 1, "{human}");
    let (_, after) = porcelain.split_once("draft-out\t").expect("the summary");
    assert_eq!(after.matches(CLASH_RECORD).count(), 1, "{porcelain}");
}
