//! `ctxm show` with format-2 target rendering, `-p`/`--preset`, quoted `template(p1,p2)`
//! shorthand, `--var`, and `(unrendered)` markers (REQ-014 §1.3, §2).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Output;

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::library_repo::{manifest_path, LibraryRepo};

const AGENT_MANIFEST: &str = r#"
[template]
format = 2

[variables]
agent_dir = ".claude"
file = "CLAUDE.md"

[presets.codex]
agent_dir = ".codex"

[[entry]]
fragment = "agent/rules.md"
target = "{{ agent_dir }}/{{ file }}"
merge-type = "markdown-merge"

[[entry]]
fragment = "agent/project.md"
target = "{{ project.name }}/notes.md"
"#;

fn preset_library() -> (Sandbox, LibraryRepo) {
    let library = LibraryRepo::init();
    library.write(&manifest_path("agent"), AGENT_MANIFEST.as_bytes());
    library.write("local/fragments/agent/rules.md", b"# Rules\n");
    library.write("local/fragments/agent/project.md", b"# Project\n");
    library.write(
        "local/presets/codex.toml",
        b"[variables]\nagent_dir = \".library-codex\"\nfile = \"AGENTS.md\"\n",
    );
    library.write(
        "local/presets/agents-file.toml",
        b"[variables]\nfile = \"AGENTS.md\"\n",
    );
    library.commit_all("add agent template and presets");
    (Sandbox::with_empty_home(), library)
}

fn run_in(sandbox: &Sandbox, library: &LibraryRepo, arguments: &[&str]) -> Output {
    sandbox.run_with(arguments, &[("CTXM_LIBRARY", library.path())])
}

fn snapshots(
    sandbox: &Sandbox,
    library: &LibraryRepo,
) -> (BTreeMap<PathBuf, Vec<u8>>, BTreeMap<PathBuf, Vec<u8>>) {
    (snapshot_of(sandbox.home()), snapshot_of(library.path()))
}

// catches: render-target-paths, apply-with-presets — ctxm show ignores format-2 target rendering,
// -p/--preset (comma or repeated), template(p1,p2) shorthand, template-local preset override, or
// --var precedence.
#[test]
fn show_renders_format_2_targets_with_defaults_presets_shorthand_and_vars() {
    let (sandbox, library) = preset_library();

    let default_out = stdout_of(&run_in(&sandbox, &library, &["show", "agent"]));
    assert!(
        default_out.contains("agent/rules.md -> .claude/CLAUDE.md (markdown-merge) from agent"),
        "{default_out}"
    );

    // Template-local [presets.codex] overrides library codex.toml, then agents-file sets file.
    let comma = stdout_of(&run_in(
        &sandbox,
        &library,
        &["show", "agent", "-p", "codex,agents-file"],
    ));
    let repeated = stdout_of(&run_in(
        &sandbox,
        &library,
        &["show", "agent", "-p", "codex", "--preset", "agents-file"],
    ));
    let shorthand = stdout_of(&run_in(
        &sandbox,
        &library,
        &["show", "agent(codex,agents-file)"],
    ));
    for out in [&comma, &repeated, &shorthand] {
        assert!(
            out.contains("agent/rules.md -> .codex/AGENTS.md (markdown-merge) from agent"),
            "{out}"
        );
    }

    // --var overrides presets and defaults.
    let with_var = stdout_of(&run_in(
        &sandbox,
        &library,
        &["show", "agent", "-p", "codex", "--var", "agent_dir=.cursor"],
    ));
    assert!(
        with_var.contains("agent/rules.md -> .cursor/CLAUDE.md (markdown-merge) from agent"),
        "{with_var}"
    );
}

// catches: render-target-paths — ctxm show fails on unfilled target variables (e.g. project.name)
// instead of marking them `(unrendered)` in human output and keeping raw expression in porcelain.
#[test]
fn show_marks_unfilled_targets_unrendered_in_human_and_raw_in_porcelain() {
    let (sandbox, library) = preset_library();

    let human = run_in(&sandbox, &library, &["show", "agent", "-p", "codex"]);
    assert_eq!(exit_code(&human), 0, "{}", stderr_of(&human));
    let human_text = stdout_of(&human);
    assert!(
        human_text.contains(
            "agent/project.md -> {{ project.name }}/notes.md (unrendered) (default) from agent"
        ),
        "{human_text}"
    );

    let porcelain = run_in(
        &sandbox,
        &library,
        &["--porcelain", "show", "agent", "-p", "codex"],
    );
    assert_eq!(exit_code(&porcelain), 0, "{}", stderr_of(&porcelain));
    let porcelain_text = stdout_of(&porcelain);
    assert!(
        porcelain_text
            .contains("\nentry\tagent/rules.md\t.codex/CLAUDE.md\tmarkdown-merge\tplain\tagent\n"),
        "{porcelain_text}"
    );
    assert!(
        porcelain_text.contains(
            "\nentry\tagent/project.md\t{{ project.name }}/notes.md\tdefault\tplain\tagent\n"
        ),
        "{porcelain_text}"
    );
}

// catches: apply-with-presets — ctxm show accepts combining shorthand with -p, duplicate/invalid/
// unknown presets, or invalid --var names, or writes to disk on refusal.
#[test]
fn show_refuses_combined_shorthand_invalid_presets_or_bad_vars_and_writes_nothing() {
    let (sandbox, library) = preset_library();
    let before = snapshots(&sandbox, &library);
    let cases: &[&[&str]] = &[
        &["show", "agent(codex)", "-p", "agents-file"],
        &["show", "agent", "-p", "codex,codex"],
        &["show", "agent", "-p", "codex", "-p", "codex"],
        &["show", "agent", "-p", "../evil"],
        &["show", "agent", "-p", ""],
        &["show", "agent", "-p", "nonesuch"],
        &["show", "agent", "--var", "project=evil"],
        &["show", "agent", "--var", "1bad=x"],
    ];
    for arguments in cases {
        let output = run_in(&sandbox, &library, arguments);
        assert_eq!(exit_code(&output), 1, "{arguments:?}");
        assert!(stderr_of(&output).contains("error:"), "{arguments:?}");
        assert!(stdout_of(&output).is_empty(), "{arguments:?}");
    }
    assert_eq!(snapshots(&sandbox, &library), before);
}
