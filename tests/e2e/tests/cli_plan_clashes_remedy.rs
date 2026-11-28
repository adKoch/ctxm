//! The clash warning of a review names the newer release that removes it, in the words and the
//! `clash` fields `status` uses; when the clashes cannot be read, the review says so in one note
//! and is otherwise what it was (REQ-010 d; behaviour `use-two-versions`), through the binary.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::{ok, snapshots};
use ctxm_e2e::release_tags::damage_manifest;
use ctxm_e2e::two_versions::two_versions_with_a_remedy;

const REMEDIED: &str = "clash\tcoding\tversion\t2.0\tversion\t3.0\tpython@1.1\tcoding@3.0\t\
                        coding/notes.md\tcoding.md\n";
const REMEDY_WORDS: &str = "; `python@1.1` links `coding@3.0` only and would remove the clash\n";
const NOTE: &str = "note: version clashes left out: ";

fn remedied_with_docs() -> ApplySandbox {
    let sandbox = two_versions_with_a_remedy();
    sandbox.template(
        "docs",
        "[[entry]]\nfragment = \"docs.md\"\ntarget = \"docs.md\"\n",
    );
    sandbox.fragment("docs.md", b"Docs.\n");
    sandbox.commit();
    sandbox
}

// catches: the remedy of a clash named in `status` but not in a review, or in other words or
// other fields than `status` uses.
#[test]
fn a_clash_a_newer_release_removes_names_it_in_the_review_as_in_status() {
    let sandbox = remedied_with_docs();
    let before = snapshots(&sandbox, sandbox.home());

    let status = ok(&sandbox, &["--porcelain", "status"]);
    let human = ok(&sandbox, &["apply", "docs", "--dry-run"]);
    let porcelain = ok(&sandbox, &["--porcelain", "apply", "docs", "--dry-run"]);

    assert!(status.contains(REMEDIED), "{status}");
    assert!(porcelain.contains(REMEDIED), "{porcelain}");
    assert!(human.contains(REMEDY_WORDS), "{human}");
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: clashes that cannot be read stopping the review, changing the plan or its
// identifier, the exit code or the write, or showing as "no clash" without a note.
#[test]
fn clashes_that_cannot_be_read_leave_a_note_and_the_plan_as_it_was() {
    let sandbox = remedied_with_docs();
    let identifier = identifier_of(&sandbox.run(&["apply", "docs", "--dry-run"]));
    let release = sandbox
        .library
        .repository()
        .revparse_single("python@1.1^{commit}");
    damage_manifest(
        &sandbox.library,
        "python",
        &release.expect("a release").id().to_string(),
    );

    let human = sandbox.run(&["apply", "docs", "--dry-run"]);
    let porcelain = sandbox.run(&["--porcelain", "apply", "docs", "--dry-run"]);

    assert_eq!(identifier_of(&human), identifier);
    assert!(stdout_of(&porcelain).contains(&format!("\t{identifier}\t")));
    for output in [&human, &porcelain] {
        assert_eq!(exit_code(output), 0, "{}", stderr_of(output));
        let (stdout, stderr) = (stdout_of(output), stderr_of(output));
        assert!(
            !stdout.contains("warning:") && !stdout.contains("clash\t"),
            "{stdout}"
        );
        assert_eq!(stderr.matches(NOTE).count(), 1, "{stderr}");
        assert!(!stdout.contains(NOTE), "{stdout}");
    }
    ok(&sandbox, &["apply", "docs", "--yes", &identifier]);
    assert!(sandbox.read("docs.md").contains("Docs."));
}
