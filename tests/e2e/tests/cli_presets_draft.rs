//! End-to-end CLI tests for REQ-014 `ctxm draft` with `-p`/`--preset`, quoted shorthand,
//! project-wide vs `--template` instance-scoped variables, bare-name ambiguity, and porcelain.

use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::presets_sandbox::{agent_sandbox, apply_yes, assert_refused};

// catches: apply-multiple-instances, set a draft's value, apply the draft with a value — draft
// add/remove/set-var/remove-var/show ignore presets, instance scoping, or bare-name ambiguity.
#[test]
fn draft_supports_preset_instances_scoped_vars_porcelain_and_apply() {
    let sandbox = agent_sandbox();

    let added = sandbox.run(&["draft", "add", "agent", "-p", "claude"]);
    assert_eq!(exit_code(&added), 0, "{}", stderr_of(&added));
    assert!(stdout_of(&added).contains("templates: agent(claude)"));

    let added2 = sandbox.run(&["draft", "add", "agent(antigravity)"]);
    assert_eq!(exit_code(&added2), 0, "{}", stderr_of(&added2));
    assert!(stdout_of(&added2).contains("templates: agent(claude), agent(antigravity)"));

    // Project-wide value applies to both; instance-scoped value overrides only claude.
    let set_proj = sandbox.run(&["draft", "set-var", "x=proj-x"]);
    assert_eq!(exit_code(&set_proj), 0, "{}", stderr_of(&set_proj));
    let set_inst = sandbox.run(&[
        "draft",
        "set-var",
        "x=claude-x",
        "--template",
        "agent",
        "-p",
        "claude",
    ]);
    assert_eq!(exit_code(&set_inst), 0, "{}", stderr_of(&set_inst));
    let inst_out = stdout_of(&set_inst);
    assert!(inst_out.contains("values: x=proj-x"), "{inst_out}");
    assert!(
        inst_out.contains("values (agent(claude)): x=claude-x"),
        "{inst_out}"
    );

    // Porcelain draft show emits canonical instance labels and trailing instance field on draft-value.
    let show_porcelain = stdout_of(&sandbox.run(&["--porcelain", "draft", "show"]));
    assert!(
        show_porcelain.contains("\ndraft-template\tagent(claude)\n"),
        "{show_porcelain}"
    );
    assert!(
        show_porcelain.contains("\ndraft-template\tagent(antigravity)\n"),
        "{show_porcelain}"
    );
    assert!(
        show_porcelain.contains("\ndraft-value\tx\tproj-x\n"),
        "{show_porcelain}"
    );
    assert!(
        show_porcelain.contains("\ndraft-value\tx\tclaude-x\tagent(claude)\n"),
        "{show_porcelain}"
    );

    // Line attribution in `draft show <file>` names the canonical instance label.
    let file_show = stdout_of(&sandbox.run(&["draft", "show", "CLAUDE.md"]));
    assert!(file_show.contains("agent(claude)"), "{file_show}");
    assert!(file_show.contains("x=claude-x"), "{file_show}");

    let file_other = stdout_of(&sandbox.run(&["draft", "show", "AGENTS.md"]));
    assert!(file_other.contains("agent(antigravity)"), "{file_other}");
    assert!(file_other.contains("x=proj-x"), "{file_other}");

    // Applying the draft writes both instances with their scoped values.
    apply_yes(&sandbox, &["apply"]);
    assert!(sandbox.read("CLAUDE.md").contains("x=claude-x"));
    assert!(sandbox.read("AGENTS.md").contains("x=proj-x"));
    assert_eq!(sandbox.read(".gitignore"), "ctxm/tmp/\n");
}

// catches: set a draft's value, apply-multiple-instances — bare-name ambiguity, instance
// remove-var, or combining shorthand with -p mishandled in draft subcommands.
#[test]
fn draft_refuses_ambiguous_bare_names_and_removes_instance_scoped_values() {
    let sandbox = agent_sandbox();
    assert_eq!(
        exit_code(&sandbox.run(&["draft", "add", "agent", "-p", "claude"])),
        0
    );
    assert_eq!(
        exit_code(&sandbox.run(&["draft", "add", "agent", "-p", "antigravity"])),
        0
    );

    // Bare template name is refused ambiguously on remove, set-var, and remove-var.
    assert_refused(&sandbox, &["draft", "remove", "agent"], "agent(claude)");
    assert_refused(
        &sandbox,
        &["draft", "set-var", "x=1", "--template", "agent"],
        "--preset",
    );
    assert_refused(
        &sandbox,
        &["draft", "remove-var", "x", "--template", "agent"],
        "--preset",
    );

    // Combined shorthand + -p is refused.
    assert_refused(
        &sandbox,
        &["draft", "add", "agent(p1)", "-p", "p2"],
        "cannot combine",
    );
    assert_refused(
        &sandbox,
        &["draft", "remove", "agent(claude)", "-p", "p1"],
        "cannot combine",
    );

    // Set and remove an instance-scoped value via shorthand and flag.
    assert_eq!(
        exit_code(&sandbox.run(&[
            "draft",
            "set-var",
            "x=only-claude",
            "--template",
            "agent(claude)"
        ])),
        0
    );
    let removed = sandbox.run(&[
        "draft",
        "remove-var",
        "x",
        "--template",
        "agent",
        "-p",
        "claude",
    ]);
    assert_eq!(exit_code(&removed), 0, "{}", stderr_of(&removed));
    assert!(!stdout_of(&removed).contains("only-claude"));

    // Removing one instance with -p leaves the other.
    let drop_one = sandbox.run(&["draft", "remove", "agent", "-p", "claude"]);
    assert_eq!(exit_code(&drop_one), 0, "{}", stderr_of(&drop_one));
    assert!(stdout_of(&drop_one).contains("templates: agent(antigravity)"));
}
