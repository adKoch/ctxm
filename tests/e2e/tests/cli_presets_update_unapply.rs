//! End-to-end CLI tests for REQ-014 update, file moves on variable change, bare-name ambiguity
//! refusals, and `update --all` matching by bare template name (Scenarios 4 and 6).

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::presets_sandbox::{agent_sandbox, apply_yes, assert_refused, release_head};

// catches: render-target-paths, update-one-template — variable change fails to move a managed
// file safely (drop unedited old path, keep locally edited old path).
#[test]
fn variable_change_moves_managed_file_safely_for_unedited_and_edited_files() {
    let sandbox = agent_sandbox();
    apply_yes(
        &sandbox,
        &[
            "apply",
            "agent",
            "-p",
            "claude",
            "--var",
            "rules_file=OLD.md",
        ],
    );
    assert!(sandbox.project().join("OLD.md").is_file());

    // Unedited OLD.md is removed when rules_file moves to NEW.md.
    apply_yes(
        &sandbox,
        &[
            "update",
            "agent",
            "-p",
            "claude",
            "--var",
            "rules_file=NEW.md",
        ],
    );
    assert!(!sandbox.project().join("OLD.md").exists());
    assert!(sandbox.project().join("NEW.md").is_file());
    assert!(sandbox.read("NEW.md").contains("# NEW.md"));

    // Locally edited NEW.md is kept (not lost) when rules_file moves to FINAL.md.
    sandbox.project_file("NEW.md", b"# NEW.md\nx=base y=default-y\nlocal note\n");
    apply_yes(
        &sandbox,
        &["update", "agent(claude)", "--var", "rules_file=FINAL.md"],
    );
    assert!(sandbox.project().join("FINAL.md").is_file());
    assert!(
        sandbox.read("NEW.md").contains("local note"),
        "locally edited old file must be kept"
    );
}

// catches: apply-multiple-instances, update-one-template — bare template name silently picks a
// preset instance instead of refusing and listing applied instances with -p/--preset.
#[test]
fn bare_name_refuses_ambiguously_on_update_and_unapply_while_bare_update_updates_all() {
    let sandbox = agent_sandbox();
    apply_yes(&sandbox, &["apply", "agent", "-p", "claude"]);
    apply_yes(&sandbox, &["apply", "agent", "-p", "antigravity"]);

    // Scenario 6: bare `unapply --template agent` refuses listing applied instances and `-p`.
    let unapply_out = assert_refused(
        &sandbox,
        &["unapply", "--template", "agent"],
        "agent(claude)",
    );
    let unapply_err = stderr_of(&unapply_out);
    assert!(unapply_err.contains("agent(antigravity)"), "{unapply_err}");
    assert!(unapply_err.contains("--preset"), "{unapply_err}");

    // Bare `update agent` refuses with the same ambiguity error.
    let update_out = assert_refused(&sandbox, &["update", "agent"], "agent(claude)");
    let update_err = stderr_of(&update_out);
    assert!(update_err.contains("agent(antigravity)"), "{update_err}");
    assert!(update_err.contains("--preset"), "{update_err}");

    // Combining shorthand and -p is refused on both update and unapply.
    assert_refused(
        &sandbox,
        &["update", "agent(claude)", "-p", "antigravity"],
        "cannot combine",
    );
    assert_refused(
        &sandbox,
        &[
            "unapply",
            "--template",
            "agent(claude)",
            "-p",
            "antigravity",
        ],
        "cannot combine",
    );

    // Release agent@2.0: `ctxm update` (no argument) updates both applied instances.
    sandbox.fragment("agent/planner.md", b"planner v2: x={{ x }}, y={{ y }}\n");
    sandbox.commit();
    release_head(&sandbox, "agent", "2.0");

    let updated = apply_yes(&sandbox, &["update"]);
    assert!(updated.contains("agent(claude)"), "{updated}");
    assert!(updated.contains("agent(antigravity)"), "{updated}");
    assert!(sandbox
        .read(".claude/agents/planner.md")
        .contains("planner v2"));
    assert!(sandbox
        .read(".agent/agents/planner.md")
        .contains("planner v2"));
}

// catches: update-one-template — `ctxm update --all <bare-template>` fails to match projects that
// applied preset instances of that template.
#[test]
fn update_all_matches_multi_instance_project_by_bare_template_name() {
    let sandbox = agent_sandbox();
    apply_yes(&sandbox, &["apply", "agent", "-p", "claude"]);
    apply_yes(&sandbox, &["apply", "agent", "-p", "antigravity"]);

    sandbox.fragment("agent/planner.md", b"planner v3: x={{ x }}\n");
    sandbox.commit();
    release_head(&sandbox, "agent", "2.0");

    let out = sandbox.answering("y\n", &["update", "--all", "agent"]);
    assert_eq!(exit_code(&out), 0, "{}", stderr_of(&out));
    let stdout = stdout_of(&out);
    assert!(stdout.contains("updated"), "{stdout}");
    assert!(sandbox
        .read(".claude/agents/planner.md")
        .contains("planner v3"));
    assert!(sandbox
        .read(".agent/agents/planner.md")
        .contains("planner v3"));
}
