//! A template pinned to a version in the lock (format 8, REQ-010 §2.6, A1.4): the version and
//! the commit its release named are saved and read back, an older lock reads as commit pins, and
//! a pin that reads as no pin is refused naming its template.

use super::applied_history;
use super::pin_support::version_pin;
use crate::history::{parse_lock, render_lock, HistoryError, PinProblem, TemplatePin};

const FULL_ID: &str = "0123456789abcdef0123456789abcdef01234567";

/// catches: a version pin is saved without its version or its commit, or reads back as a
/// commit pin.
#[test]
fn a_version_pin_reads_back_with_its_version_and_commit() {
    let mut history = applied_history();
    history.templates[0].pin = version_pin("2.1-a", FULL_ID);

    let text = render_lock(&history).unwrap();

    assert!(
        text.contains(&format!("version = \"2.1-a\"\ncommit = \"{FULL_ID}\"\n")),
        "{text}"
    );
    assert_eq!(parse_lock(&text).unwrap(), history);
}

/// catches: a lock ctxm 0.7 wrote (format 6) or one of format 7 stops reading, or reads a
/// template as anything but a commit pin.
#[test]
fn a_lock_from_before_format_8_reads_every_template_as_a_commit_pin() {
    let text = render_lock(&applied_history()).unwrap();

    for older in ["version = 6", "version = 7"] {
        let history = parse_lock(&text.replace("version = 8", older)).unwrap();

        let pin = &history.templates[0].pin;
        assert_eq!(pin, &TemplatePin::Commit("c0ffee1".to_string()), "{older}");
    }
}

/// catches: a lock older than format 8 that names a version is read as a version pin.
#[test]
fn a_version_in_a_lock_before_format_8_is_refused() {
    let mut history = applied_history();
    history.templates[0].pin = version_pin("2.0", FULL_ID);
    let text = render_lock(&history)
        .unwrap()
        .replace("version = 8", "version = 7");

    let error = parse_lock(&text).unwrap_err();

    assert!(
        matches!(&error, HistoryError::Unreadable(m) if m.contains("version 8")),
        "{error}"
    );
}

/// catches: a version outside the grammar in the lock is read, repaired, or refused without
/// naming its template.
#[test]
fn a_malformed_version_in_the_lock_is_refused_naming_its_template() {
    let mut history = applied_history();
    history.templates[0].pin = version_pin("2.0", FULL_ID);
    let text = render_lock(&history).unwrap();

    for malformed in [
        "",
        "2",
        "2.x",
        "2.01",
        "2.0-",
        "2.0@x",
        "../2.0",
        "2.0\\u001b[2J",
    ] {
        let hostile = text.replace("\"2.0\"", &format!("\"{malformed}\""));

        let error = parse_lock(&hostile).unwrap_err();

        let refused = matches!(&error, HistoryError::InvalidPin { template, problem: PinProblem::Version(_) } if template == "go");
        assert!(refused, "{malformed}: {error:?}");
        assert!(!error.to_string().contains('\u{1b}'), "{error}");
    }
}

/// catches: a commit pin that names a branch, a tag, a revision or too few digits is read, so
/// the pin could move with the library.
#[test]
fn a_commit_pin_that_is_no_commit_id_is_refused_naming_its_template() {
    let text = render_lock(&applied_history()).unwrap();

    for hostile in not_commit_ids() {
        let error = parse_lock(&text.replace("c0ffee1", &hostile)).unwrap_err();

        assert_eq!(error, not_a_commit_id("go", &hostile), "{hostile}");
        assert!(error.to_string().contains("template `go`"), "{error}");
    }
}

/// catches: the commit beside a version, which the release is checked against, is read
/// without the check a commit pin gets.
#[test]
fn a_version_pins_commit_that_is_no_commit_id_is_refused_naming_its_template() {
    for hostile in not_commit_ids() {
        let mut history = applied_history();
        history.templates[0].pin = version_pin("2.0", &hostile);

        let error = render_lock(&history).unwrap_err();

        assert_eq!(error, not_a_commit_id("go", &hostile), "{hostile}");
    }
}

/// A branch, a tag (a release's own too), revision expressions, too few digits, too many, and
/// a letter outside hex.
fn not_commit_ids() -> Vec<String> {
    let mut texts: Vec<String> = [
        "main", "v1.0", "go@2.0", "HEAD", "HEAD~1", "c0f", "c0ffee1g",
    ]
    .map(String::from)
    .to_vec();
    texts.push("a".repeat(41));
    texts
}

fn not_a_commit_id(template: &str, commit: &str) -> HistoryError {
    HistoryError::InvalidPin {
        template: template.to_string(),
        problem: PinProblem::NotACommitId(commit.to_string()),
    }
}

/// catches: an abbreviated commit beside a version is read, so the release's full id is never
/// compared against what the project recorded (4A's inspection, nit 2); and a commit pin that
/// may stay an abbreviation is refused with it.
#[test]
fn a_version_pins_commit_must_be_the_full_id_and_a_commit_pins_need_not() {
    let mut history = applied_history();
    history.templates[0].pin = version_pin("2.0", "c0ffee1");

    let error = render_lock(&history).unwrap_err();

    let expected = PinProblem::NotAFullCommitId("c0ffee1".to_string());
    let refused = HistoryError::InvalidPin {
        template: "go".to_string(),
        problem: expected,
    };
    assert_eq!(error, refused);
    assert!(render_lock(&applied_history()).is_ok());
}
