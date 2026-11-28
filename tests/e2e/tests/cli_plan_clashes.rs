//! Two versions writing one entry are warned of in every review of a project's templates
//! (REQ-010 d; behaviour `use-two-versions`), as `ctxm status` warns: `apply` of a first template
//! and of an added one, `update` (every template, one, up to date or not) and `unapply
//! --template`, human and `--porcelain`, through the binary. The draft's reviews are in
//! `cli_plan_clashes_draft.rs`, the remedy in `cli_plan_clashes_remedy.rs`, the clashes left out
//! in `cli_plan_clashes_unread.rs` and the records' order in `cli_plan_clashes_order.rs`.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{agreed, ok, snapshots};
use ctxm_e2e::two_versions::{
    both_versions_in_one_template, two_versions_library, two_versions_side_by_side, CLASH_HEADLINE,
    CLASH_RECORD,
};

fn with_docs(sandbox: &ApplySandbox) {
    sandbox.template(
        "docs",
        "[[entry]]\nfragment = \"docs.md\"\ntarget = \"docs.md\"\n",
    );
    sandbox.fragment("docs.md", b"Docs.\n");
    sandbox.commit();
}

/// The warning once, before the first line that starts `then`, and no escape code.
fn assert_warned_before(review: &str, then: &str) {
    assert_eq!(review.matches(CLASH_HEADLINE).count(), 1, "{review}");
    let (before, after) = review.split_once(CLASH_HEADLINE).expect("the warning");
    assert!(after.contains(then), "{review}");
    assert!(!before.contains(then), "{review}");
    assert!(!review.contains('\u{1b}'), "{review}");
}

/// The `clash` record once, right after the `plan` record and before the first `change`.
fn assert_recorded_after_plan(records: &str) {
    assert_eq!(records.matches(CLASH_RECORD).count(), 1, "{records}");
    let kinds: Vec<&str> = records
        .lines()
        .filter_map(|l| l.split('\t').next())
        .collect();
    let at = |kind| kinds.iter().position(|found| *found == kind).expect(kind);
    assert_eq!(at("clash"), at("plan") + 1, "{records}");
    assert!(at("clash") < at("change"), "{records}");
}

// catches: the first template of a project reviewed without the clash it reads itself.
#[test]
fn the_first_template_warns_of_the_two_versions_it_links() {
    let sandbox = two_versions_library();
    both_versions_in_one_template(&sandbox);
    let before = snapshots(&sandbox, sandbox.home());

    let human = ok(&sandbox, &["apply", "both", "--dry-run"]);
    let porcelain = ok(&sandbox, &["--porcelain", "apply", "both", "--dry-run"]);

    assert_warned_before(&human, "create     coding.md");
    assert_recorded_after_plan(&porcelain);
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: a template added to a project reviewed without the clash its templates already have,
// in a dry run, before the question, or in a `--yes` run.
#[test]
fn an_added_template_warns_in_a_dry_run_and_before_the_question() {
    let sandbox = two_versions_side_by_side();
    with_docs(&sandbox);
    let before = snapshots(&sandbox, sandbox.home());

    let human = ok(&sandbox, &["apply", "docs", "--dry-run"]);
    let porcelain = ok(&sandbox, &["--porcelain", "apply", "docs", "--dry-run"]);
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    let asked = agreed(&sandbox, &["apply", "docs"]);

    assert_warned_before(&human, "unchanged  coding.md");
    assert_recorded_after_plan(&porcelain);
    assert_warned_before(&asked, "unchanged  coding.md");
}

// catches: a `--yes` run of an added template skipping the clash its review shows.
#[test]
fn an_added_template_warns_in_a_run_with_yes() {
    let sandbox = two_versions_side_by_side();
    with_docs(&sandbox);
    let dry = ok(&sandbox, &["apply", "docs", "--dry-run"]);
    let identifier = dry.lines().find_map(|line| line.strip_prefix("plan "));

    let written = ok(
        &sandbox,
        &["apply", "docs", "--yes", identifier.expect("a plan line")],
    );

    assert_warned_before(&written, "unchanged  coding.md");
}

// catches: an update that finds nothing to do hiding the clash the project still reads, in
// either form, for every template or one.
#[test]
fn an_update_with_nothing_to_do_still_warns() {
    let sandbox = two_versions_side_by_side();
    let before = snapshots(&sandbox, sandbox.home());

    for scope in [&["update"][..], &["update", "python"]] {
        let human = ok(&sandbox, scope);
        let porcelain = ok(&sandbox, &[&["--porcelain"], scope].concat());

        assert!(human.contains("up to date"), "{human}");
        assert_eq!(human.matches(CLASH_HEADLINE).count(), 1, "{human}");
        assert!(porcelain.contains("up-to-date\t"), "{porcelain}");
        assert_eq!(porcelain.matches(CLASH_RECORD).count(), 1, "{porcelain}");
    }
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
}

// catches: an update review without the clash, or with it after the file list, for every
// template, for one, and in a `--yes` run.
#[test]
fn an_update_with_news_warns_before_its_files() {
    let sandbox = two_versions_side_by_side();
    with_docs(&sandbox);
    sandbox.template(
        "godot",
        "[[entry]]\nlink = \"coding@3.0\"\n\n[[entry]]\nlink = \"docs\"\n",
    );
    sandbox.commit();
    let before = snapshots(&sandbox, sandbox.home());

    for scope in [&["update"][..], &["update", "godot"]] {
        let human = ok(&sandbox, &[scope, &["--dry-run"]].concat());
        let porcelain = ok(
            &sandbox,
            &[&["--porcelain"], scope, &["--dry-run"]].concat(),
        );

        assert_warned_before(&human, "create     docs.md");
        assert_recorded_after_plan(&porcelain);
    }
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    assert_warned_before(&agreed(&sandbox, &["update"]), "create     docs.md");
}

// catches: `unapply --template` of one of several reviewed without the clash the remaining
// templates still read.
#[test]
fn taking_out_one_template_warns_of_the_clash_the_others_keep() {
    let sandbox = two_versions_side_by_side();
    with_docs(&sandbox);
    agreed(&sandbox, &["apply", "docs"]);
    let before = snapshots(&sandbox, sandbox.home());

    let human = ok(&sandbox, &["unapply", "--template", "docs", "--dry-run"]);
    let porcelain = ok(
        &sandbox,
        &["--porcelain", "unapply", "--template", "docs", "--dry-run"],
    );

    assert_warned_before(&human, "unchanged  coding.md");
    assert_recorded_after_plan(&porcelain);
    assert_eq!(snapshots(&sandbox, sandbox.home()), before);
    assert_warned_before(
        &agreed(&sandbox, &["unapply", "--template", "docs"]),
        "unchanged  coding.md",
    );
}

// catches: `update --all` reviewing a project without its clash.
#[test]
fn update_all_warns_in_each_projects_review() {
    let sandbox = two_versions_side_by_side();
    with_docs(&sandbox);
    sandbox.template(
        "python",
        "[[entry]]\nlink = \"coding@2.0\"\n\n[[entry]]\nlink = \"docs\"\n",
    );
    sandbox.commit();

    let output = sandbox.answering_in(sandbox.home(), "n\n", &["update", "--all", "python"]);

    let stdout = ctxm_e2e::cli_sandbox::stdout_of(&output);
    assert_warned_before(&stdout, "create     docs.md");
}
