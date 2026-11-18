//! Tester's milestone 1 probes for release 0.7 (REQ-009 §2.1, §2.2, §2a.4-§2a.6): templates
//! out of name order sharing a linked base, the owner's edits, clashes, refusals, dry runs.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};

const CODING: &str = r#"[[entry]]
fragment = "coding.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;
const ZED: &str = r#"[[entry]]
link = "coding"

[[entry]]
fragment = "zed.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "zed-rule.md"
target = ".claude/rules/zed.md"
"#;
const ALPHA: &str = r#"[[entry]]
link = "coding"

[[entry]]
fragment = "alpha.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

fn lib() -> ApplySandbox {
    let s = ApplySandbox::empty();
    s.template("coding", CODING);
    s.template("zed", ZED);
    s.template("alpha", ALPHA);
    s.fragment("coding.md", b"# Coding\n\nShared base.\n");
    s.fragment("zed.md", b"# Zed\n\nFrom zed.\n");
    s.fragment("zed-rule.md", b"Zed rule.\n");
    s.fragment("alpha.md", b"# Alpha\n\nFrom alpha.\n");
    s.commit();
    s.project_file("CLAUDE.md", b"# Mine\n\nMy notes.\n");
    s
}

fn ok(s: &ApplySandbox, args: &[&str]) {
    let o = s.answering("y\n", args);
    assert_eq!(
        exit_code(&o),
        0,
        "{args:?}: {}{}",
        stderr_of(&o),
        stdout_of(&o)
    );
}

fn lock_names(s: &ApplySandbox) -> Vec<String> {
    s.read(".ctxm/ctxm.lock")
        .lines()
        .filter(|l| l.trim_start().starts_with("name = "))
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn order_added_is_kept_and_shared_base_written_once() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let claude = s.read("CLAUDE.md");
    assert_eq!(claude.matches("Shared base.").count(), 1, "{claude}");
    assert!(
        claude.find("From zed").unwrap() < claude.find("From alpha").unwrap(),
        "{claude}"
    );
    let names = lock_names(&s);
    let z = names.iter().position(|n| n.contains("\"zed\"")).unwrap();
    let a = names.iter().position(|n| n.contains("\"alpha\"")).unwrap();
    assert!(z < a, "{names:?}");
    // status lists in order
    let st = stdout_of(&s.run(&["status"]));
    assert!(st.find("zed").unwrap() < st.find("alpha").unwrap(), "{st}");
    // applying again is refused pointing to update
    let again = s.answering("y\n", &["apply", "zed"]);
    assert_ne!(exit_code(&again), 0);
    assert!(
        stderr_of(&again).contains("update"),
        "{}",
        stderr_of(&again)
    );
}

#[test]
fn dry_run_writes_nothing_and_stale_identifier_is_refused() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    let before = s.snapshot();
    let r = s.run(&["apply", "alpha", "--dry-run"]);
    assert_eq!(exit_code(&r), 0, "{}", stderr_of(&r));
    assert_eq!(before, s.snapshot());
    let bad = s.run(&["apply", "alpha", "--yes", "nonsense"]);
    assert_ne!(exit_code(&bad), 0);
    assert_eq!(before, s.snapshot());
}

#[test]
fn unapply_template_keeps_owner_edit_in_other_section() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let edited = s
        .read("CLAUDE.md")
        .replace("From alpha.", "From alpha, edited by me.");
    s.project_file("CLAUDE.md", edited.as_bytes());
    let r = s.run(&["unapply", "--template", "zed", "--dry-run"]);
    assert_eq!(exit_code(&r), 0, "{}{}", stderr_of(&r), stdout_of(&r));
    let w = s.run(&["unapply", "--template", "zed", "--yes", &identifier_of(&r)]);
    assert_eq!(exit_code(&w), 0, "{}{}", stderr_of(&w), stdout_of(&w));
    let claude = s.read("CLAUDE.md");
    assert!(claude.contains("From alpha, edited by me."), "{claude}");
    assert!(!claude.contains("From zed"), "{claude}");
    assert!(!s.project().join(".claude/rules/zed.md").exists());
    let names = lock_names(&s);
    assert!(
        names.iter().any(|n| n.contains("alpha")) && !names.iter().any(|n| n.contains("zed")),
        "{names:?}"
    );
}

#[test]
fn clash_in_taken_out_section_is_conflicted_or_held_not_lost() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let edited = s
        .read("CLAUDE.md")
        .replace("From zed.", "From zed, mine now.");
    s.project_file("CLAUDE.md", edited.as_bytes());
    let r = s.run(&["unapply", "--template", "zed", "--dry-run"]);
    eprintln!("{}", stdout_of(&r));
    let w = s.run(&["unapply", "--template", "zed", "--yes", &identifier_of(&r)]);
    let claude = s.read("CLAUDE.md");
    eprintln!(
        "exit {} out {}\n{claude}\n{}",
        exit_code(&w),
        stdout_of(&w),
        s.read(".ctxm/ctxm.lock")
    );
    assert!(claude.contains("mine now"), "owner edit lost: {claude}");
    let all = s.answering("y\n", &["unapply"]);
    let claude = s.read("CLAUDE.md");
    eprintln!(
        "ALL exit {} {}{}\n{claude}",
        exit_code(&all),
        stdout_of(&all),
        stderr_of(&all)
    );
    assert!(claude.contains("mine now"), "owner edit lost: {claude}");
}

#[test]
fn unapply_everything_restores_original_with_edit() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let edited = s
        .read("CLAUDE.md")
        .replace("My notes.", "My notes.\n\nTrailing owner line.");
    s.project_file("CLAUDE.md", edited.as_bytes());
    let r = s.run(&["unapply", "--dry-run"]);
    assert_eq!(exit_code(&r), 0, "{}", stderr_of(&r));
    let w = s.run(&["unapply", "--yes", &identifier_of(&r)]);
    assert_eq!(exit_code(&w), 0, "{}{}", stderr_of(&w), stdout_of(&w));
    let claude = s.read("CLAUDE.md");
    eprintln!(
        "REVIEW {}\nWRITE {}{}",
        stdout_of(&r),
        stdout_of(&w),
        stderr_of(&w)
    );
    assert!(
        claude.contains("My notes.") && claude.contains("Trailing owner line."),
        "{claude}"
    );
    assert!(
        !claude.contains("From zed") && !claude.contains("Shared base"),
        "{claude}"
    );
    assert!(!s.project().join(".ctxm").exists() || !s.project().join(".ctxm/ctxm.lock").exists());
    assert!(!s.project().join(".claude/rules/zed.md").exists());
}

#[test]
fn unknown_template_unapply_refused_and_nothing_written() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let before = s.snapshot();
    let o = s.answering("y\n", &["unapply", "--template", "nope"]);
    assert_eq!(exit_code(&o), 1);
    assert!(stderr_of(&o).contains("nope"));
    assert_eq!(before, s.snapshot());
}

#[test]
fn update_conflict_with_two_templates_is_reported() {
    let s = lib();
    ok(&s, &["apply", "zed"]);
    ok(&s, &["apply", "alpha"]);
    let edited = s
        .read("CLAUDE.md")
        .replace("From alpha.", "From alpha, mine.");
    s.project_file("CLAUDE.md", edited.as_bytes());
    s.fragment("alpha.md", b"# Alpha\n\nFrom alpha v2.\n");
    s.fragment("zed.md", b"# Zed\n\nFrom zed v2.\n");
    s.commit();
    let r = s.run(&["update", "--dry-run"]);
    eprintln!("{}{}", stdout_of(&r), stderr_of(&r));
    let w = s.run(&["update", "--yes", &identifier_of(&r)]);
    let claude = s.read("CLAUDE.md");
    eprintln!("exit {}\n{claude}", exit_code(&w));
    assert!(claude.contains("mine"), "{claude}");
    assert!(
        claude.contains("zed v2") || claude.contains("<<<<<<<"),
        "{claude}"
    );
    let st = s.run(&["status"]);
    eprintln!("{}", stdout_of(&st));
}
