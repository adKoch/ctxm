//! The draft's reviews warn of two versions writing one entry (REQ-010 d; behaviour
//! `use-two-versions`): `draft show` and the apply of the draft, human and `--porcelain`, through
//! the binary.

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
// after the file list, or as a record out of its place among the `draft` records.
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
    let (records, files) = porcelain.split_once("draft-file\t").expect("the files");
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{porcelain}");
    assert!(!files.contains("clash\t"), "{porcelain}");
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
