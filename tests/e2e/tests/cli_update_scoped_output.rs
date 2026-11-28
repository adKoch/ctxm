//! What `ctxm update` says about the templates it moves (REQ-010 A1.3; cli rule 4): a scoped
//! update's records name the template named alone, as its human lines do, and a plain update of
//! commit-pinned templates prints no pin line beside its heading.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{agreed, ok};
use ctxm_e2e::released_templates::{commit_template, release_template, TemplateRelease};
use ctxm_e2e::update_pins_sandbox::{coding_at_2_1_b, planned};

/// The lines of `records` whose first field, the kind, is `kind`.
fn records_of<'a>(records: &'a str, kind: &str) -> Vec<&'a str> {
    let prefix = format!("{kind}\t");
    records
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect()
}

/// catches: the porcelain of a scoped update names every template, as if `nix` were looked at.
#[test]
fn a_scoped_update_at_its_latest_says_only_the_named_template_is_up_to_date() {
    let sandbox = coding_at_2_1_b();
    commit_template(&sandbox.library, "nix", "its second commit");

    let records = ok(&sandbox, &["--porcelain", "update", "coding"]);

    let up_to_date = records_of(&records, "up-to-date");
    assert_eq!(up_to_date.len(), 1, "{records}");
    assert!(
        up_to_date[0].starts_with("up-to-date\tcoding\t"),
        "{records}"
    );
}

/// catches: the porcelain of a scoped update names every template, as if `nix` were looked at.
#[test]
fn a_scoped_update_written_reports_only_the_named_template_applied() {
    let sandbox = coding_at_2_1_b();
    commit_template(&sandbox.library, "nix", "its second commit");
    release_template(&sandbox.library, &coding_at("3.0"));
    let identifier = planned(&sandbox, &["update", "coding"]);

    let arguments = ["--porcelain", "update", "coding", "--yes", &identifier];
    let records = ok(&sandbox, &arguments);

    let applied = records_of(&records, "applied");
    assert_eq!(applied.len(), 1, "{records}");
    assert!(applied[0].starts_with("applied\tcoding\t"), "{records}");
}

/// catches: a plain update of commit-pinned templates prints pin lines its heading already says.
#[test]
fn a_plain_update_of_commit_pinned_templates_prints_no_pin_line() {
    let sandbox = ApplySandbox::empty();
    for template in ["coding", "nix"] {
        commit_template(&sandbox.library, template, "its first commit");
    }
    for template in ["coding", "nix"] {
        agreed(&sandbox, &["apply", template]);
    }
    for template in ["coding", "nix"] {
        commit_template(&sandbox.library, template, "its second commit");
    }

    let review = ok(&sandbox, &["update", "--dry-run"]);

    assert!(
        review.starts_with("update templates coding, nix (commit "),
        "{review}"
    );
    let pin_lines = review
        .lines()
        .filter(|line| line.starts_with("  template "));
    assert_eq!(pin_lines.count(), 0, "{review}");
}

fn coding_at(version: &str) -> TemplateRelease<'_> {
    TemplateRelease {
        template: "coding",
        version,
        released_at: 900,
    }
}
