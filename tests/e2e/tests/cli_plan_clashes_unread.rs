//! Clashes that cannot be read leave one `note:` line on stderr in every review, and the review,
//! the exit code and the write as they were (REQ-010 d; behaviour `use-two-versions`): `update`
//! with news and with nothing to do, `unapply --template` and `draft show`. The apply of an added
//! template is in `cli_plan_clashes_remedy.rs`; the note of `update --all` names the project
//! (`commands/clashes/tests.rs`).

use std::process::Output;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::{agreed, ok, snapshots};
use ctxm_e2e::release_tags::damage_manifest;
use ctxm_e2e::two_versions::two_versions_with_a_remedy;

const NOTE: &str = "note: version clashes left out";

/// `two_versions_with_a_remedy` with `docs` applied, where `python@1.1`, the release the remedy
/// reads, can no longer be read; the project's pins (`python@1.0`, the head) still can.
fn unreadable_remedy() -> ApplySandbox {
    let sandbox = two_versions_with_a_remedy();
    sandbox.template(
        "docs",
        "[[entry]]\nfragment = \"docs.md\"\ntarget = \"docs.md\"\n",
    );
    sandbox.fragment("docs.md", b"Docs.\n");
    sandbox.commit();
    agreed(&sandbox, &["apply", "docs"]);
    sandbox.template(
        "python",
        "# python at the head\n[[entry]]\nlink = \"coding@3.0\"\n",
    );
    sandbox.commit();
    agreed(&sandbox, &["update", "docs"]);
    let release = sandbox
        .library
        .repository()
        .revparse_single("python@1.1^{commit}");
    let commit = release.expect("a release").id().to_string();
    damage_manifest(&sandbox.library, "python", &commit);
    sandbox
}

/// One note line, nothing of the clash on stdout, and the exit code `expected`.
fn assert_noted_once(output: &Output, expected: i32) {
    let (stdout, stderr) = (stdout_of(output), stderr_of(output));
    assert_eq!(exit_code(output), expected, "{stderr}");
    let notes: Vec<&str> = stderr.lines().filter(|line| line.contains(NOTE)).collect();
    assert_eq!(notes.len(), 1, "{stderr}");
    assert!(
        notes[0].starts_with(NOTE) && notes[0].len() < 400,
        "{stderr}"
    );
    assert!(
        !stdout.contains("warning: `coding") && !stdout.contains("clash\t"),
        "{stdout}"
    );
}

// catches: unread clashes in `update` stopping its review or changing its exit code, with
// nothing to do or with news, in either form.
#[test]
fn an_update_notes_the_clashes_it_could_not_read() {
    let sandbox = unreadable_remedy();
    let up_to_date = |porcelain: &[&str]| sandbox.run(&[porcelain, &["update", "docs"]].concat());
    for porcelain in [&[][..], &["--porcelain"]] {
        assert_noted_once(&up_to_date(porcelain), 0);
    }
    sandbox.fragment("docs.md", b"Docs, newer.\n");
    sandbox.commit();
    let before = snapshots(&sandbox, sandbox.home());

    for porcelain in [&[][..], &["--porcelain"]] {
        let news = sandbox.run(&[porcelain, &["update", "docs", "--dry-run"]].concat());
        assert_noted_once(&news, 0);
        assert!(stdout_of(&news).contains("docs.md"), "{}", stdout_of(&news));
    }
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: unread clashes stopping `unapply --template` or changing what it writes.
#[test]
fn taking_out_a_template_notes_the_clashes_it_could_not_read() {
    let sandbox = unreadable_remedy();
    let before = snapshots(&sandbox, sandbox.home());

    let dry = sandbox.run(&["unapply", "--template", "docs", "--dry-run"]);
    let records = sandbox.run(&["--porcelain", "unapply", "--template", "docs", "--dry-run"]);
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    let written = sandbox.answering("y\n", &["unapply", "--template", "docs"]);

    assert_noted_once(&dry, 0);
    assert_noted_once(&records, 0);
    assert_noted_once(&written, 0);
    assert!(!sandbox.project().join("docs.md").exists());
}

// catches: unread clashes stopping `draft show`, in either form or with `--out`.
#[test]
fn draft_show_notes_the_clashes_it_could_not_read() {
    let sandbox = unreadable_remedy();
    sandbox.project_file("own.md", b"Own.\n");
    ok(
        &sandbox,
        &["draft", "add-file", "own.md", "--target", "OWN.md"],
    );
    let out = sandbox.home().join("out");
    let before = snapshots(&sandbox, sandbox.home());

    for porcelain in [&[][..], &["--porcelain"]] {
        assert_noted_once(&sandbox.run(&[porcelain, &["draft", "show"]].concat()), 0);
    }
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    let written = sandbox.run(&["draft", "show", "--out", &out.to_string_lossy()]);
    assert_noted_once(&written, 0);
}
