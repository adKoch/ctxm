//! What `ctxm template release` marks as able to run code (ADR-008,
//! `.claude/rules/network-security.md` 10, `.claude/rules/cli.md` 7): the release is the gate to
//! projects, so its review, its records and its `d` diff mark what an apply would, at the project
//! path an entry lands it. The rest of the command: `cli_template_release.rs`.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::release_tags::{release, ReleaseTag};

/// A library whose template `kit` has one entry per `(fragment, target)` and the fragments'
/// files as given, all committed.
fn kit(entries: &[(&str, &str)], fragments: &[(&str, &[u8])]) -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("kit", &manifest(entries));
    for (path, bytes) in fragments {
        sandbox.fragment(path, bytes);
    }
    sandbox.commit();
    sandbox
}

fn manifest(entries: &[(&str, &str)]) -> String {
    let entry = |(fragment, target): &(&str, &str)| {
        format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"{target}\"\n\n")
    };
    entries.iter().map(entry).collect()
}

/// What `template release kit <version>` prints with `extra` after it and `answers` on stdin.
fn printed(sandbox: &ApplySandbox, version: &str, extra: &[&str], answers: &str) -> String {
    let arguments = [&["template", "release", "kit", version][..], extra].concat();
    let output = sandbox.answering(answers, &arguments);
    assert!(
        [0, 3].contains(&exit_code(&output)),
        "{}",
        stderr_of(&output)
    );
    stdout_of(&output)
}

/// The records of a dry run after the `library` record: `release`, then the files and marks.
fn dry_run_records(sandbox: &ApplySandbox, version: &str) -> Vec<String> {
    let porcelain = [
        "--porcelain",
        "template",
        "release",
        "kit",
        version,
        "--dry-run",
    ];
    let output = sandbox.run(&porcelain);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    let stdout = stdout_of(&output);
    let mut lines = stdout.lines().map(str::to_string);
    let library = lines.next().unwrap_or_default();
    assert!(library.starts_with("library\t"), "{stdout}");
    lines.collect()
}

/// The `release-file` and `mark` records, and the `release` record's count of changes that can
/// run code (its last field; the identifier before it differs per run).
fn files_and_count(records: &[String]) -> (Vec<&str>, &str) {
    assert!(records[0].starts_with("release\t"), "{records:?}");
    let count = records[0].rsplit('\t').next().unwrap_or_default();
    (records[1..].iter().map(String::as_str).collect(), count)
}

// catches: a fragment that starts with `#!` but is not executable released unmarked in the
// review, the records or the `d` diff, because only the executable bit was looked at.
#[test]
fn a_script_that_is_not_executable_is_marked_in_the_review_the_records_and_the_diff() {
    let sandbox = kit(
        &[("kit/run.sh", "tools/run.sh")],
        &[("kit/run.sh", b"#!/bin/sh\n")],
    );

    let stdout = printed(&sandbox, "1.0", &[], "d\nn\n");

    let mark = "           !! CAN RUN CODE: script (starts with #!)\n";
    let count = "2 changes can run code (marked !!).\n";
    let review = format!("create     fragment kit/run.sh\n{mark}{count}");
    assert!(stdout.contains(&review), "{stdout}");
    let diff = format!("{mark}--- /dev/null\n+++ b/kit/run.sh\n");
    assert!(stdout.contains(&diff), "{stdout}");
    let records = dry_run_records(&sandbox, "1.0");
    let (files, _) = files_and_count(&records);
    let fragment = [
        "release-file\tfragment\tkit/run.sh\tcreate\tplain",
        "mark\ttools/run.sh\tscript",
    ];
    assert_eq!(files[2..], fragment);
}

// catches: a fragment landing where a tool runs it (`.envrc`, `.mcp.json`, Claude Code's
// settings, inside `.git`) released unmarked, or marked at the fragment's path instead of the
// project path that runs it.
#[test]
fn fragments_targeted_where_a_tool_runs_them_are_marked_at_their_targets() {
    let sandbox = kit_at_tool_targets();

    let records = dry_run_records(&sandbox, "1.0");

    let (files, count) = files_and_count(&records);
    let reasons = ["envrc", "mcp-servers", "claude-settings", "git-folder"];
    let fragment = |index: usize| {
        let file = format!("release-file\tfragment\tkit/{index}\tcreate\tplain");
        [
            file,
            format!("mark\t{}\t{}", TOOL_TARGETS[index], reasons[index]),
        ]
    };
    let expected: Vec<String> = (0..4).flat_map(fragment).collect();
    assert_eq!(files[5..], expected, "{records:?}");
    assert_eq!(count, "5");
    let review = printed(&sandbox, "1.0", &["--dry-run"], "");
    let mark = "!! CAN RUN CODE: direnv runs .envrc";
    assert!(review.contains(mark), "{review}");
}

const TOOL_TARGETS: [&str; 4] = [
    ".envrc",
    ".mcp.json",
    ".claude/settings.json",
    ".git/hooks/x",
];

/// `kit` with plain text fragments `kit/0` to `kit/3`, each at one of `TOOL_TARGETS`.
fn kit_at_tool_targets() -> ApplySandbox {
    let paths = ["kit/0", "kit/1", "kit/2", "kit/3"];
    let entries: Vec<(&str, &str)> = paths.into_iter().zip(TOOL_TARGETS).collect();
    let fragments = paths.map(|path| (path, &b"plain text\n"[..]));
    kit(&entries, &fragments)
}

// catches: a release whose only change is `template.toml` retargeting an unchanged fragment at
// `.envrc` released unmarked: the fragment is not in the review, so only the `template.toml`
// line can carry the mark.
#[test]
fn retargeting_an_unchanged_fragment_marks_the_template_toml_line() {
    let sandbox = kit(&[("kit/env", "notes/env")], &[("kit/env", b"export A=1\n")]);
    let released = sandbox.library.head();
    release(
        &sandbox.library,
        &ReleaseTag::on(&released, "kit", "1.0").at(100),
    );
    sandbox.template("kit", &manifest(&[("kit/env", ".envrc")]));
    sandbox.commit();

    let records = dry_run_records(&sandbox, "1.1");

    let manifest = [
        "release-file\tmanifest\ttemplate.toml\tmodify\tplain",
        "mark\t.envrc\tenvrc",
    ];
    assert_eq!(files_and_count(&records), (manifest.to_vec(), "1"));
    let review = printed(&sandbox, "1.1", &["--dry-run"], "");
    let line = "modify     template.toml\n           !! CAN RUN CODE: direnv runs .envrc\n";
    assert!(review.contains(line), "{review}");
}

// catches: a directory fragment marked as a whole, or not at all, instead of each file below it
// on the project path it lands at.
#[test]
fn a_directory_fragment_marks_the_script_inside_it_on_its_own_target() {
    let fragments: [(&str, &[u8]); 2] = [
        ("kit/bin/notes.md", b"Notes.\n"),
        ("kit/bin/run", b"#!/bin/sh\n"),
    ];
    let sandbox = kit(&[("kit/bin", "tools")], &fragments);

    let records = dry_run_records(&sandbox, "1.0");

    let expected = [
        "release-file\tmanifest\ttemplate.toml\tcreate\tplain",
        "mark\ttools/run\tscript",
        "release-file\tfragment\tkit/bin/notes.md\tcreate\tplain",
        "release-file\tfragment\tkit/bin/run\tcreate\tplain",
        "mark\ttools/run\tscript",
    ];
    assert_eq!(files_and_count(&records), (expected.to_vec(), "2"));
}
