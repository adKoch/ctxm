//! End-to-end CLI tests for REQ-014 apply, presets, multi-instance, status/porcelain, and legacy
//! lock/manifest compatibility (Scenarios 1, 2, 3, and 5).

use std::fs;

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::presets_sandbox::{
    agent_sandbox, apply_yes, assert_refused, registry_text, release_head,
};

// catches: render-target-paths, apply-with-presets — rendered target lands at wrong path or a
// path-escaping variable/preset writes outside the project.
#[test]
fn target_path_renders_with_preset_and_refuses_escape() {
    let sandbox = agent_sandbox();
    apply_yes(&sandbox, &["apply", "agent", "--preset", "claude"]);
    assert!(sandbox
        .project()
        .join(".claude/agents/planner.md")
        .is_file());
    assert_eq!(
        sandbox.read(".claude/agents/planner.md"),
        "planner: x=base, y=default-y\n"
    );

    let escaping = agent_sandbox();
    assert_refused(
        &escaping,
        &["apply", "agent", "--var", "agent_dir=../escape"],
        "..",
    );
    assert!(!escaping.project().join(".ctxm/ctxm.lock").exists());
}

// catches: apply-multiple-instances — two preset instances collide, duplicate shared .gitignore,
// omit canonical instance labels in status/porcelain, or unregister while a sibling remains.
#[test]
fn applying_two_preset_instances_deduplicates_shared_file_and_unapplies_one_safely() {
    let sandbox = agent_sandbox();
    apply_yes(&sandbox, &["apply", "agent", "-p", "claude"]);
    apply_yes(&sandbox, &["apply", "agent", "-p", "antigravity"]);

    assert!(sandbox.project().join("CLAUDE.md").is_file());
    assert!(sandbox.project().join("AGENTS.md").is_file());
    assert_eq!(sandbox.read(".gitignore"), "ctxm/tmp/\n");

    let lock = sandbox.read(".ctxm/ctxm.lock");
    assert!(lock.contains("agent(claude)"), "{lock}");
    assert!(lock.contains("agent(antigravity)"), "{lock}");

    let status_out = sandbox.run(&["status"]);
    assert_eq!(exit_code(&status_out), 0, "{}", stderr_of(&status_out));
    let status = stdout_of(&status_out);
    assert!(status.contains("template agent(claude)@1.0"), "{status}");
    assert!(
        status.contains("template agent(antigravity)@1.0"),
        "{status}"
    );
    assert!(
        status.contains(".gitignore (agent(claude), agent(antigravity))"),
        "{status}"
    );

    let porcelain = stdout_of(&sandbox.run(&["--porcelain", "status"]));
    assert!(
        porcelain.contains("\napplied\tagent(claude)\tlocal\t"),
        "{porcelain}"
    );
    assert!(
        porcelain.contains("\napplied\tagent(antigravity)\tlocal\t"),
        "{porcelain}"
    );
    assert!(
        porcelain.contains("\nfile\t.gitignore\tunchanged\tagent(claude)\tagent(antigravity)\n"),
        "{porcelain}"
    );

    apply_yes(
        &sandbox,
        &["unapply", "--template", "agent", "-p", "claude"],
    );
    assert!(!sandbox.project().join("CLAUDE.md").exists());
    assert!(sandbox.project().join("AGENTS.md").is_file());
    assert_eq!(sandbox.read(".gitignore"), "ctxm/tmp/\n");
    assert!(
        registry_text(&sandbox).contains("agent"),
        "project must stay registered while agent(antigravity) remains"
    );

    apply_yes(&sandbox, &["unapply", "--template", "agent(antigravity)"]);
    assert!(!sandbox.project().join(".ctxm/ctxm.lock").exists());
    assert!(
        !registry_text(&sandbox).contains(&sandbox.project().display().to_string()),
        "project must be unregistered after last instance is removed"
    );
}

// catches: apply-with-presets — preset order, repeated -p, shorthand, instance --var precedence,
// or refusing combined shorthand+flag and empty/duplicate preset lists fails.
#[test]
fn composable_presets_precedence_shorthand_and_input_refusals() {
    let sandbox = agent_sandbox();
    apply_yes(
        &sandbox,
        &["apply", "agent", "-p", "p1,p2", "--var", "y=override"],
    );
    assert_eq!(
        sandbox.read(".default/agents/planner.md"),
        "planner: x=two, y=override\n"
    );

    // Distinct preset order is a distinct instance, accepted via repeated -p.
    apply_yes(
        &sandbox,
        &[
            "apply",
            "agent",
            "-p",
            "p2",
            "-p",
            "p1",
            "--var",
            "rules_file=ALT.md",
        ],
    );
    assert!(sandbox.project().join("ALT.md").is_file());
    assert!(sandbox.read("ALT.md").contains("x=one y=from-p1"));

    // Shorthand works and duplicate instance is refused.
    assert_refused(&sandbox, &["apply", "agent(p1,p2)"], "already applied");
    assert_refused(
        &sandbox,
        &["apply", "agent(p1)", "-p", "p2"],
        "cannot combine",
    );
    assert_refused(
        &sandbox,
        &["apply", "agent", "-p", "p1,p1"],
        "listed more than once",
    );
    assert_refused(&sandbox, &["apply", "agent", "-p", ""], "empty");
}

// catches: legacy format-1 manifest or lock v8 fails to load, or saving omits lock version 9 and
// ctxm_version.
#[test]
fn legacy_manifest_and_lock_v8_load_and_upgrade_to_v9_with_ctxm_version() {
    let sandbox = ApplySandbox::empty().exact();
    sandbox.template(
        "legacy",
        "[[entry]]\nfragment = \"legacy/notes.md\"\ntarget = \"literal/{{b}}.md\"\nmerge-type = \"replace\"\n",
    );
    sandbox.fragment("legacy/notes.md", b"hello legacy\n");
    let commit = sandbox.commit();
    release_head(&sandbox, "legacy", "1.0");

    // Write a lock v8 by hand matching the applied legacy file.
    sandbox.project_file("literal/{{b}}.md", b"hello legacy\n");
    sandbox.project_file(".ctxm/rendered/literal/{{b}}.md", b"hello legacy\n");
    let lock_v8 = format!(
        "version = 8\n\n[[templates]]\nname = \"legacy\"\nsource = \"local\"\ncommit = \"{commit}\"\nversion = \"1.0\"\n\n[[files]]\npath = \"literal/{{{{b}}}}.md\"\ntemplates = [\"legacy\"]\nmerge_type = \"replace\"\nexecutable = false\nbase = false\nconflicted = false\n"
    );
    sandbox.project_file(".ctxm/ctxm.lock", lock_v8.as_bytes());

    let status = sandbox.run(&["--porcelain", "status"]);
    assert_eq!(exit_code(&status), 0, "{}", stderr_of(&status));
    let out = stdout_of(&status);
    assert!(
        out.contains(&format!("\napplied\tlegacy\tlocal\t{commit}\t1.0\n")),
        "plain template porcelain must stay byte-compatible:\n{out}"
    );

    // Release 2.0 and update: saving upgrades the lock to version 9 with ctxm_version.
    sandbox.fragment("legacy/notes.md", b"hello v2\n");
    sandbox.commit();
    release_head(&sandbox, "legacy", "2.0");
    apply_yes(&sandbox, &["update"]);
    assert_eq!(sandbox.read("literal/{{b}}.md"), "hello v2\n");

    let upgraded = fs::read_to_string(sandbox.project().join(".ctxm/ctxm.lock")).unwrap();
    assert!(upgraded.starts_with("version = 9\n"), "{upgraded}");
    let expected_version = format!("ctxm_version = \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(upgraded.contains(&expected_version), "{upgraded}");
}
