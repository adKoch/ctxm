//! The words of a refused commit pin (REQ-010 A1.4, 4K; network-security rule 3): one line that
//! names the template, escaped, and echoes the commit escaped and cut.

use crate::library::{CommitPin, CommitProblem, LibraryError, PinOrigin};

const PROBLEMS: [CommitProblem; 3] = [
    CommitProblem::NotHeld,
    CommitProblem::Ambiguous,
    CommitProblem::NotACommitId,
];

fn each_refusal(template: &str, commit: &str) -> Vec<String> {
    let mut words = Vec::new();
    for origin in [PinOrigin::Asked, PinOrigin::Recorded] {
        let pin = CommitPin {
            template,
            commit,
            origin,
        };
        words.extend(PROBLEMS.map(|problem| pin.refused(problem).to_string()));
    }
    words
}

// catches: a refused commit of 100 KB echoed whole, so one request floods the line and the log,
// or a cut that splits an escape.
#[test]
fn a_commit_of_100_kb_is_echoed_cut_at_64_printed_characters() {
    let hostile = format!("\u{202e}{}", "f".repeat(100 * 1024));
    let shown = format!("\\u{{202e}}{}...", "f".repeat(64 - 8));

    for words in each_refusal("coding", &hostile) {
        assert!(words.contains(&shown), "{words}");
        assert!(words.len() < 400, "{} characters: {words}", words.len());
    }
}

// catches: a refusal of a pin that names no template, prints a hostile template name or commit
// as it came, or takes more than one line, whichever pin it is and wherever it came from.
#[test]
fn every_refusal_names_the_template_escaped_on_one_line() {
    for words in each_refusal("a\nb\u{1b}[31m", "c0\nde\u{1b}") {
        assert!(
            words.starts_with("template `a\\nb\\u{1b}[31m`: "),
            "{words}"
        );
        assert!(words.contains("c0\\nde\\u{1b}"), "{words}");
        assert!(
            !words.contains('\n') && !words.contains('\u{1b}'),
            "{words:?}"
        );
    }
}

// catches: a recorded pin's refusal that does not say it is the template's pin in the project,
// so a user who named another template cannot tell why this one is named (4Kd inspection r1,
// nit 10).
#[test]
fn a_recorded_pins_refusal_says_the_project_pins_the_template_there() {
    let pin = CommitPin {
        template: "coding",
        commit: "c0de",
        origin: PinOrigin::Recorded,
    };
    for problem in PROBLEMS {
        let words = pin.refused(problem).to_string();
        assert!(
            words.starts_with("template `coding`: the project pins the template to "),
            "{words}"
        );
    }
}

// catches: the raw form of a refused pin (a porcelain field) showing the template or the commit
// escaped, so the adapter escapes them twice, or cutting the commit at another character than
// the line does.
#[test]
fn the_raw_message_keeps_the_names_as_they_came_and_cuts_the_commit_alike() {
    // The line break counts as its two escaped characters, so both forms cut at one place.
    let hostile = format!("c0\nde{}", "f".repeat(100));
    let pin = CommitPin {
        template: "a\nb",
        commit: &hostile,
        origin: PinOrigin::Recorded,
    };
    let refusal = LibraryError::CommitPin(pin.refused(CommitProblem::NotHeld));

    let raw = refusal.raw_message();

    assert!(raw.starts_with("template `a\nb`: "), "{raw:?}");
    assert!(
        raw.contains(&format!("`c0\nde{}...`", "f".repeat(64 - 6))),
        "{raw:?}"
    );
}
