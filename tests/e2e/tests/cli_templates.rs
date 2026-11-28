//! `ctxm templates`, `ctxm show`, colours, `--porcelain` and exit codes (TSK-027).

use ctxm_e2e::apply_sandbox::snapshot_of;
use ctxm_e2e::claude_library::claude_workflow_library;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of, Sandbox};
use ctxm_e2e::library_repo::{manifest_path, LibraryRepo};
use ctxm_e2e::released_templates::coding_released;

/// A sandbox whose environment points at the Claude-workflow library.
fn with_library() -> (Sandbox, LibraryRepo) {
    let (library, _) = claude_workflow_library();
    (Sandbox::with_empty_home(), library)
}

fn run_in(sandbox: &Sandbox, library: &LibraryRepo, arguments: &[&str]) -> std::process::Output {
    sandbox.run_with(arguments, &[("CTXM_LIBRARY", library.path())])
}

#[test]
fn templates_are_listed_sorted() {
    let (sandbox, library) = with_library();
    let output = run_in(&sandbox, &library, &["templates"]);
    assert_eq!(exit_code(&output), 0);
    assert_eq!(
        stdout_of(&output),
        "claude-base\ngame\nrust\nrust-then-game\n"
    );
}

#[test]
fn porcelain_templates_are_tagged_records_after_the_library_record() {
    let (sandbox, library) = with_library();
    let output = run_in(&sandbox, &library, &["--porcelain", "templates"]);
    let lines: Vec<String> = stdout_of(&output).lines().map(str::to_string).collect();
    let expected_first = format!("library\tenvironment\t{}", library.path().display());
    assert_eq!(lines[0], expected_first);
    assert_eq!(lines[1], "template\tclaude-base");
    assert_eq!(lines.len(), 5);
    assert!(stderr_of(&output).is_empty());
}

#[test]
fn show_prints_entries_in_order_with_targets_merge_types_and_sources() {
    let (sandbox, library) = with_library();
    let output = run_in(&sandbox, &library, &["show", "game"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let text = stdout_of(&output);
    let claude =
        text.find("claude/CLAUDE.md -> CLAUDE.md (markdown-merge, rendered) from claude-base");
    let toml = text.find("rust/rustfmt.toml -> rustfmt.toml (toml-override) from game");
    assert!(claude.is_some() && toml.is_some(), "{text}");
    assert!(claude < toml, "{text}");
}

#[test]
fn porcelain_show_has_the_documented_records() {
    let (sandbox, library) = with_library();
    let output = run_in(&sandbox, &library, &["--porcelain", "show", "rust"]);
    let text = stdout_of(&output);
    assert!(text.contains("\ntemplate\trust\n"), "{text}");
    assert!(
        text.contains(
            "\nentry\tclaude/CLAUDE.md\tCLAUDE.md\tmarkdown-merge\trendered\tclaude-base\n"
        ),
        "{text}"
    );
    assert!(text.contains("\nvariable\tlang\trust\n"), "{text}");
}

#[test]
fn text_from_a_template_cannot_put_escape_sequences_on_the_terminal() {
    let (sandbox, library) = with_library();
    let manifest = "[variables]\nlang = \"\\u001b[31mred\\u0007\"\n\n[[entry]]\nlink = \"rust\"\n";
    library.write("local/templates/hostile/template.toml", manifest.as_bytes());
    library.commit_all("add hostile");
    for arguments in [
        &["show", "hostile"][..],
        &["--porcelain", "show", "hostile"][..],
    ] {
        let output = run_in(&sandbox, &library, arguments);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
        assert!(!stdout_of(&output).contains('\u{1b}'));
        assert!(stdout_of(&output).contains("\\u{1b}[31mred"));
    }
}

#[test]
fn the_preview_and_the_porcelain_output_escape_the_same_text_the_same_way() {
    let (sandbox, library) = with_library();
    let manifest = "[variables]\nlang = \"it's \\\"q\\\" \\\\ \\u001b \\u200b\"\n\n[[entry]]\nlink = \"rust\"\n";
    library.write("local/templates/quoted/template.toml", manifest.as_bytes());
    library.commit_all("add quoted");
    let escaped = "it's \\\"q\\\" \\\\ \\u{1b} \\u{200b}";
    for arguments in [
        &["show", "quoted"][..],
        &["--porcelain", "show", "quoted"][..],
    ] {
        let output = run_in(&sandbox, &library, arguments);
        assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
        assert!(
            stdout_of(&output).contains(escaped),
            "{}",
            stdout_of(&output)
        );
    }
}

#[test]
fn piped_output_and_no_color_carry_no_colour_codes() {
    let (sandbox, library) = with_library();
    let plain = run_in(&sandbox, &library, &["show", "game"]);
    let variables = [
        ("CTXM_LIBRARY", library.path()),
        ("NO_COLOR", library.path()),
    ];
    let no_color = sandbox.run_with(&["show", "game"], &variables);
    for output in [plain, no_color] {
        assert!(!stdout_of(&output).contains('\u{1b}'));
        assert!(!stderr_of(&output).contains('\u{1b}'));
    }
}

#[test]
fn failures_exit_with_one_and_print_an_error_without_colour() {
    let (sandbox, library) = with_library();
    let unknown = run_in(&sandbox, &library, &["show", "nonesuch"]);
    assert_eq!(exit_code(&unknown), 1);
    assert!(stderr_of(&unknown).contains("error:"));
    assert!(!stderr_of(&unknown).contains('\u{1b}'));
    assert_eq!(exit_code(&run_in(&sandbox, &library, &["frobnicate"])), 1);
}

#[test]
fn help_and_the_docs_list_the_same_exit_codes() {
    let help = stdout_of(&Sandbox::with_empty_home().run(&["--help"]));
    let docs = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/cli.md"))
        .expect("docs/cli.md exists");
    let code_lines: Vec<&str> = help
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()))
        .collect();
    assert_eq!(code_lines.len(), 4, "{help}");
    for line in code_lines {
        assert!(docs.contains(line), "docs/cli.md lacks {line:?}");
    }
}

/// `coding` released as 2.0 writing `coding.md`, then changed to write `other.md`.
fn coding_changed_after_2_0() -> (Sandbox, LibraryRepo) {
    let (library, _) = coding_released();
    library.write(
        &manifest_path("coding"),
        b"[[entry]]\nfragment = \"coding/notes.md\"\ntarget = \"other.md\"\n",
    );
    library.commit_all("coding after 2.0");
    (Sandbox::with_empty_home(), library)
}

/// catches: `show coding@2.0` shows the library as it is now, or drops the version.
#[test]
fn show_with_a_version_prints_the_template_as_of_that_version() {
    let (sandbox, library) = coding_changed_after_2_0();

    let at_2_0 = stdout_of(&run_in(&sandbox, &library, &["show", "coding@2.0"]));
    let now = stdout_of(&run_in(&sandbox, &library, &["show", "coding"]));

    assert!(at_2_0.contains("coding/notes.md -> coding.md"), "{at_2_0}");
    assert!(now.contains("coding/notes.md -> other.md"), "{now}");
    assert!(at_2_0.contains("coding@2.0"), "{at_2_0}");
}

/// catches: a version, a path or a malformed version part is shown, or something is written.
#[test]
fn show_refuses_a_bad_version_or_name_and_writes_nothing() {
    let (sandbox, library) = coding_changed_after_2_0();
    let before = snapshot_of(sandbox.home());
    let refusals = [
        ("coding@9.9", "9.9"),
        ("coding@2.0@x", "template `coding@2.0@x` does not exist"),
        ("../coding@2.0", "the path leaves its folder through `..`"),
        ("/etc/passwd@2.0", "the path is absolute"),
    ];
    for (name, reason) in refusals {
        let output = run_in(&sandbox, &library, &["show", name]);
        assert_eq!(exit_code(&output), 1, "{name}");
        assert!(
            stderr_of(&output).contains(reason),
            "{name}: {}",
            stderr_of(&output)
        );
        assert!(stdout_of(&output).is_empty(), "{name}");
    }
    assert_eq!(snapshot_of(sandbox.home()), before);
}
