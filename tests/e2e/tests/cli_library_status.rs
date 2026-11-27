//! `ctxm library status` and the versions `ctxm show` lists (REQ-010 §2.5, f, A1.2, Q4;
//! behaviours `check-library-versions` and the versions' order), through the built binary.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::release_tags::{release, ReleaseTag};
use ctxm_e2e::released_templates::{
    commit_template, release_each, release_template, TemplateRelease, CODING_AS_ACCEPTED,
    CODING_ORDER_ACCEPTED,
};

/// `coding` released as accepted (latest 2.1-b), then: `coding` changed since its latest version,
/// `draft` never released, `team` linking `coding@2.0`, `broken` with a `template.toml` that is
/// not TOML, and `refused` linking a name that leaves its folder.
fn library_with_every_warning() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "coding", "work after 2.0");
    commit_template(&sandbox.library, "draft", "first draft");
    sandbox.template("team", "[[entry]]\nlink = \"coding@2.0\"\n");
    sandbox.template("broken", "[[entry\n");
    sandbox.template("refused", "[[entry]]\nlink = \"../x\"\n");
    sandbox.commit();
    sandbox
}

fn lines_of(sandbox: &ApplySandbox, arguments: &[&str]) -> Vec<String> {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output).lines().map(str::to_string).collect()
}

/// The `library-warning` records of `library status`, each split into its fields.
fn warning_records(sandbox: &ApplySandbox) -> Vec<Vec<String>> {
    lines_of(sandbox, &["--porcelain", "library", "status"])
        .iter()
        .skip(1)
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

// catches: a warning printed in another form than the core's `coding@2.1-b` sentence, or a
// listed warning turning the exit code into a failure.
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

// catches: a changed word, field order or field count in a `library-warning` record, the
// `unversioned` record's `edited` and the `unreadable` record's reason included. The TOML
// parser's own words are checked only up to the line they name.
#[test]
fn porcelain_library_status_gives_one_record_per_warning_with_fixed_words() {
    let mut records = warning_records(&library_with_every_warning());
    let broken_reason = records[0].pop().unwrap_or_default();
    let refused_reason = "template `refused`, entry 1 (link `../x`): link `../x` is refused: \
                          the path leaves its folder through `..`";
    let expected: Vec<Vec<&str>> = vec![
        vec!["library-warning", "unreadable", "broken"],
        vec![
            "library-warning",
            "unversioned",
            "coding",
            "2.1-b",
            "edited",
        ],
        vec!["library-warning", "unreleased", "draft"],
        vec!["library-warning", "unreadable", "refused", refused_reason],
        vec!["library-warning", "unreleased", "team"],
        vec![
            "library-warning",
            "links-older",
            "team",
            "coding",
            "2.0",
            "2.1-b",
        ],
    ];
    assert_eq!(records, expected);
    let toml_error = "template `broken`: template.toml is invalid: TOML parse error at line 1";
    assert!(broken_reason.starts_with(toml_error), "{broken_reason}");
}

// catches: an `unversioned` template whose links alone moved given the word of an edit, or no
// change word, in its record.
#[test]
fn porcelain_names_a_change_of_links_alone_newer_links() {
    let sandbox = ApplySandbox::empty();
    release_template(&sandbox.library, &coding_at("2.0", 100));
    sandbox.template("python", "[[entry]]\nlink = \"coding@2.0\"\n");
    let released = sandbox.commit();
    let python_1_0 = ReleaseTag::on(&released, "python", "1.0").at(150);
    release(&sandbox.library, &python_1_0);
    sandbox.template("python", "[[entry]]\nlink = \"coding\"\n");
    sandbox.commit();
    release_template(&sandbox.library, &coding_at("3.0", 200));
    let expected = [
        "library-warning",
        "unversioned",
        "python",
        "1.0",
        "newer-links",
    ];
    assert_eq!(warning_records(&sandbox), [expected]);
}

fn coding_at(version: &str, released_at: i64) -> TemplateRelease<'_> {
    TemplateRelease {
        template: "coding",
        version,
        released_at,
    }
}

// catches: a library with nothing to warn of printing nothing at all, or a porcelain record
// standing for "no warnings".
#[test]
fn a_library_with_nothing_to_warn_of_says_so_and_exits_0() {
    let sandbox = ApplySandbox::empty();
    release_template(&sandbox.library, &CODING_AS_ACCEPTED[2]);
    assert_eq!(lines_of(&sandbox, &["library", "status"]), ["no warnings"]);
    let porcelain = lines_of(&sandbox, &["--porcelain", "library", "status"]);
    assert_eq!(porcelain.len(), 1, "{porcelain:?}");
}

// catches: a missing library reported as a library with no warnings (exit 0), or with more
// than one `error:` line.
#[test]
fn library_status_without_a_library_exits_1_with_one_error_line() {
    let sandbox = ApplySandbox::empty();
    let output = sandbox.run_without_library(&["library", "status"]);
    assert_eq!(exit_code(&output), 1);
    assert_eq!(stderr_of(&output).matches("error:").count(), 1);
    assert!(stdout_of(&output).is_empty());
}

// catches: `show` listing the versions in another order than the core's latest first, in human
// or porcelain output.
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

// catches: a template never released shown with an empty version list, or given a `version`
// record.
#[test]
fn show_says_unreleased_for_a_template_never_released() {
    let sandbox = library_with_every_warning();
    let text = stdout_of(&sandbox.run(&["show", "draft"]));
    assert!(text.lines().any(|line| line == "unreleased"), "{text}");
    let records = lines_of(&sandbox, &["--porcelain", "show", "draft"]);
    assert!(records.iter().all(|line| !line.starts_with("version\t")));
}
