//! `ctxm status` names versions (REQ-010 §2.5, f, g, A1.4; behaviour `check-project-versions`):
//! a version pin as `coding@2.1-b`, a commit pin as a commit, a template never released, a newer
//! version, a link to an older one, and two versions writing one entry, through the binary.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::expected_runs::{agreed, ok, snapshots};
use ctxm_e2e::released_templates::{release_template, TemplateRelease};
use ctxm_e2e::update_pins_sandbox::coding_at_2_1_b;

fn coding_3_0(sandbox: &ApplySandbox) {
    let third = TemplateRelease {
        template: "coding",
        version: "3.0",
        released_at: 900,
    };
    release_template(&sandbox.library, &third);
}

/// `coding` released as 2.0 and 3.0 and `python` (never released) linking `coding@2.0`, both
/// applied, `python` first, then `godot` linking `coding@3.0`.
fn two_versions_side_by_side() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    for (version, released_at) in [("2.0", 100), ("3.0", 200)] {
        let made = TemplateRelease {
            template: "coding",
            version,
            released_at,
        };
        release_template(&sandbox.library, &made);
    }
    sandbox.template("python", "[[entry]]\nlink = \"coding@2.0\"\n");
    sandbox.template("godot", "[[entry]]\nlink = \"coding@3.0\"\n");
    sandbox.commit();
    for template in ["python", "godot"] {
        agreed(&sandbox, &["apply", template]);
    }
    sandbox
}

/// catches: a version pin shown as a bare name, a commit pin shown as a version, or the
/// `applied` record's trailing version field missing or present for a commit pin.
#[test]
fn a_version_pin_is_named_with_its_version_and_a_commit_pin_as_a_commit() {
    let sandbox = coding_at_2_1_b();
    let commit = sandbox.library.head();

    let human = ok(&sandbox, &["status"]);
    let porcelain = ok(&sandbox, &["--porcelain", "status"]);

    assert!(
        human.starts_with("template coding@2.1-b (commit "),
        "{human}"
    );
    assert!(
        human.contains(&format!("template nix (commit {commit}, source local)\n")),
        "{human}"
    );
    assert!(porcelain.contains("\tlocal\t"), "{porcelain}");
    let applied: Vec<&str> = porcelain
        .lines()
        .filter(|line| line.starts_with("applied\t"))
        .collect();
    assert!(
        applied[0].starts_with("applied\tcoding\tlocal\t"),
        "{applied:?}"
    );
    assert!(applied[0].ends_with("\t2.1-b"), "{applied:?}");
    assert_eq!(applied[1], format!("applied\tnix\tlocal\t{commit}"));
}

/// catches: a template never released not warned of in status, or warned of in another form.
#[test]
fn a_template_never_released_is_warned_of_with_the_commit_it_is_used_at() {
    let sandbox = coding_at_2_1_b();

    let human = ok(&sandbox, &["status"]);
    let porcelain = ok(&sandbox, &["--porcelain", "status"]);

    let nix = porcelain
        .lines()
        .find(|line| line.starts_with("applied\tnix\t"))
        .and_then(|line| line.split('\t').nth(3))
        .expect("nix applied");
    let sentence =
        format!("warning: `nix` was never released; the project uses it at commit `{nix}`");
    assert!(human.contains(&sentence), "{human}");
    let record = format!("version-warning\tunreleased\tnix\t{nix}");
    assert!(porcelain.lines().any(|line| line == record), "{porcelain}");
}

/// catches: a newer version of a pinned template not named, or named with fields out of order.
#[test]
fn a_newer_version_of_a_pinned_template_is_warned_of() {
    let sandbox = coding_at_2_1_b();
    coding_3_0(&sandbox);

    let human = ok(&sandbox, &["status"]);
    let porcelain = ok(&sandbox, &["--porcelain", "status"]);

    assert!(
        human.contains("warning: `coding@2.1-b` is used, but the latest is `coding@3.0`"),
        "{human}"
    );
    let record = "version-warning\tnewer-version\tcoding\t2.1-b\t3.0";
    assert!(porcelain.lines().any(|line| line == record), "{porcelain}");
}

/// catches: the older link of two versions side by side not named in status, or a link to the
/// latest version warned of.
#[test]
fn a_link_to_an_older_version_is_named_and_one_to_the_latest_is_not() {
    let sandbox = two_versions_side_by_side();

    let human = ok(&sandbox, &["status"]);
    let porcelain = ok(&sandbox, &["--porcelain", "status"]);

    assert!(
        human.contains("warning: `python` links `coding@2.0`, but the latest is `coding@3.0`"),
        "{human}"
    );
    assert!(!human.contains("`godot` links"), "{human}");
    let record = "version-warning\tlinks-older\tpython\tcoding\t2.0\t3.0";
    assert!(porcelain.lines().any(|line| line == record), "{porcelain}");
}

/// catches: two versions writing one entry not warned of in status, the pair named once per
/// entry instead of once with its entries under it, or the `clash` record's words and field
/// order changed.
#[test]
fn two_versions_writing_one_entry_are_warned_of_once_per_pair_of_pins() {
    let sandbox = two_versions_side_by_side();

    let human = ok(&sandbox, &["status"]);
    let porcelain = ok(&sandbox, &["--porcelain", "status"]);

    let headline = "warning: `coding@2.0` and `coding@3.0` both write 1 entry; \
                    `coding@3.0`, linked later, is used";
    assert_eq!(human.matches(headline).count(), 1, "{human}");
    assert!(
        human.contains("    `coding/notes.md` to `coding.md`\n"),
        "{human}"
    );
    let record = "clash\tcoding\tversion\t2.0\tversion\t3.0\t\t\tcoding/notes.md\tcoding.md";
    assert!(porcelain.lines().any(|line| line == record), "{porcelain}");
}

/// catches: status writing something, to the home or the library, or failing, because it now
/// reads the library.
#[test]
fn status_with_version_facts_writes_nothing_and_exits_0() {
    let sandbox = two_versions_side_by_side();

    for form in [&["status"][..], &["--porcelain", "status"]] {
        let before = snapshots(&sandbox, sandbox.home());

        let output = sandbox.run(form);

        assert_eq!(exit_code(&output), 0, "{form:?}: {}", stderr_of(&output));
        assert!(!stdout_of(&output).is_empty(), "{form:?}");
        assert_eq!(snapshots(&sandbox, sandbox.home()), before, "{form:?}");
    }
}

/// catches: a project whose library is gone refused by `status`, status inventing facts, or a
/// missing library announced or noted though nothing was read.
#[test]
fn without_a_library_status_lists_the_templates_and_no_version_facts() {
    let sandbox = coding_at_2_1_b();

    let output = sandbox.run_without_library(&["status"]);
    let porcelain = sandbox.run_without_library(&["--porcelain", "status"]);

    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    assert!(!stdout.contains("warning:"), "{stdout}");
    assert!(stdout.starts_with("template coding@2.1-b"), "{stdout}");
    assert_eq!(stderr_of(&output), "");
    assert_eq!(exit_code(&porcelain), 0, "{}", stderr_of(&porcelain));
    let records = stdout_of(&porcelain);
    assert!(records.starts_with("applied\tcoding\t"), "{records}");
    assert!(!records.contains("version-warning\t"), "{records}");
    assert_eq!(stderr_of(&porcelain), "");
}
