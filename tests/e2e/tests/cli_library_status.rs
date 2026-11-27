//! `ctxm library status` and the versions `ctxm show` lists (REQ-010 §2.5, f, A1.2, Q4;
//! behaviours `check-library-versions` and the versions' order), through the built binary.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::released_templates::{
    commit_template, release_each, release_template, CODING_AS_ACCEPTED, CODING_ORDER_ACCEPTED,
};

/// `coding` released as accepted (latest 2.1-b), then: `coding` changed since its latest version,
/// `draft` never released, `team` linking `coding@2.0`, and `broken` with a `template.toml` that
/// is not TOML.
fn library_with_every_warning() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "coding", "work after 2.0");
    commit_template(&sandbox.library, "draft", "first draft");
    sandbox.template("team", "[[entry]]\nlink = \"coding@2.0\"\n");
    sandbox.template("broken", "[[entry\n");
    sandbox.commit();
    sandbox
}

fn lines_of(sandbox: &ApplySandbox, arguments: &[&str]) -> Vec<String> {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output).lines().map(str::to_string).collect()
}

#[test]
fn library_status_warns_in_the_coding_at_form_and_exits_0() {
    let lines = lines_of(&library_with_every_warning(), &["library", "status"]);
    let text = lines.join("\n");
    assert!(text.contains("`draft` was never released"), "{text}");
    assert!(
        text.contains("`coding` has changes since `coding@2.1-b`"),
        "{text}"
    );
    assert!(
        text.contains("`team` links `coding@2.0`, but the latest is `coding@2.1-b`"),
        "{text}"
    );
    assert!(text.contains("`broken` cannot be read"), "{text}");
}

#[test]
fn porcelain_library_status_gives_one_record_per_warning_with_fixed_words() {
    let sandbox = library_with_every_warning();
    let records: Vec<Vec<String>> = lines_of(&sandbox, &["--porcelain", "library", "status"])
        .iter()
        .skip(1)
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect();
    let words: Vec<&str> = records.iter().map(|fields| fields[1].as_str()).collect();
    assert_eq!(
        words,
        [
            "unreadable",
            "unversioned",
            "unreleased",
            "unreleased",
            "links-older"
        ]
    );
    assert!(records.iter().all(|fields| fields[0] == "library-warning"));
    assert_eq!(records[1][2..], ["coding", "2.1-b"]);
    assert_eq!(records[4][2..], ["team", "coding", "2.0", "2.1-b"]);
    assert_eq!(records[0][2], "broken");
}

#[test]
fn a_library_with_nothing_to_warn_of_says_so_and_exits_0() {
    let sandbox = ApplySandbox::empty();
    release_template(&sandbox.library, &CODING_AS_ACCEPTED[2]);
    assert_eq!(lines_of(&sandbox, &["library", "status"]), ["no warnings"]);
    let porcelain = lines_of(&sandbox, &["--porcelain", "library", "status"]);
    assert_eq!(porcelain.len(), 1, "{porcelain:?}");
}

#[test]
fn library_status_without_a_library_exits_1_with_one_error_line() {
    let sandbox = ApplySandbox::empty();
    let output = sandbox.run_without_library(&["library", "status"]);
    assert_eq!(exit_code(&output), 1);
    assert_eq!(stderr_of(&output).matches("error:").count(), 1);
    assert!(stdout_of(&output).is_empty());
}

#[test]
fn show_lists_the_versions_latest_first() {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    let text = stdout_of(&sandbox.run(&["show", "coding"]));
    let listed: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.starts_with("versions"))
        .skip(1)
        .map(|line| line.split_whitespace().next().unwrap_or_default())
        .collect();
    assert_eq!(listed, CODING_ORDER_ACCEPTED);
    let records = lines_of(&sandbox, &["--porcelain", "show", "coding"]);
    let versions: Vec<&str> = records
        .iter()
        .filter(|line| line.starts_with("version\t"))
        .map(|line| line.split('\t').nth(2).unwrap_or_default())
        .collect();
    assert_eq!(versions, CODING_ORDER_ACCEPTED);
}

#[test]
fn show_says_unreleased_for_a_template_never_released() {
    let sandbox = library_with_every_warning();
    let text = stdout_of(&sandbox.run(&["show", "draft"]));
    assert!(text.lines().any(|line| line == "unreleased"), "{text}");
    let records = lines_of(&sandbox, &["--porcelain", "show", "draft"]);
    assert!(records.iter().all(|line| !line.starts_with("version\t")));
}
