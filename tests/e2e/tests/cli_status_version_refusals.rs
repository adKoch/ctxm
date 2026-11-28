//! `ctxm status` refuses a version pin whose release moved or is gone (REQ-010 A1.4): a released
//! version never changes, so its facts are never read. Exit 1, one `error:` line naming the
//! template and its tag, and the project and the library as they were, in both output forms.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::refused;
use ctxm_e2e::release_tags::{move_release, ReleaseTag};
use ctxm_e2e::released_templates::commit_template;
use ctxm_e2e::update_pins_sandbox::coding_at_2_1_b;

const FORMS: [&[&str]; 2] = [&["status"], &["--porcelain", "status"]];

/// `coding_at_2_1_b` with the tag `coding@2.1-b` moved to a later commit: the sandbox and the
/// commit the project pinned.
fn pinned_to_a_moved_release() -> (ApplySandbox, String) {
    let sandbox = coding_at_2_1_b();
    let pinned = released_commit(&sandbox);
    let later = commit_template(&sandbox.library, "coding", "work after 2.1-b");
    move_release(
        &sandbox.library,
        &ReleaseTag::on(&later, "coding", "2.1-b").at(400),
    );
    (sandbox, pinned)
}

/// `coding_at_2_1_b` with the tag `coding@2.1-b` deleted: the sandbox and the commit pinned.
fn pinned_to_a_gone_release() -> (ApplySandbox, String) {
    let sandbox = coding_at_2_1_b();
    let pinned = released_commit(&sandbox);
    sandbox
        .library
        .repository()
        .tag_delete("coding@2.1-b")
        .expect("the tag is deleted");
    (sandbox, pinned)
}

fn released_commit(sandbox: &ApplySandbox) -> String {
    let tag = sandbox
        .library
        .repository()
        .revparse_single("coding@2.1-b^{commit}")
        .expect("the release");
    tag.id().to_string()
}

/// The refusal names the pin and its tag, on one `error:` line.
fn assert_names_the_pin(message: &str, pinned: &str) {
    let named = format!("error: template `coding` is pinned to version 2.1-b at commit `{pinned}`");
    let errors: Vec<&str> = message
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(errors.len(), 1, "{message}");
    assert!(errors[0].starts_with(&named), "{message}");
    assert!(errors[0].contains("`coding@2.1-b`"), "{message}");
}

/// catches: `status` reading the facts of a version whose release now names another commit,
/// or refusing it without saying which pin, or writing to the project or the library.
#[test]
fn a_version_pin_whose_release_moved_is_refused_by_status_in_both_forms() {
    let (sandbox, pinned) = pinned_to_a_moved_release();

    for form in FORMS {
        let message = refused(&sandbox, form);

        assert_names_the_pin(&message, &pinned);
        assert!(message.contains("names commit `"), "{form:?}: {message}");
    }
}

/// catches: `status` taking a version whose release was deleted as one never released, or
/// refusing it without saying which pin, or writing to the project or the library.
#[test]
fn a_version_pin_whose_release_is_gone_is_refused_by_status_in_both_forms() {
    let (sandbox, pinned) = pinned_to_a_gone_release();

    for form in FORMS {
        let message = refused(&sandbox, form);

        assert_names_the_pin(&message, &pinned);
        assert!(
            message.contains("has no release of it any more"),
            "{form:?}: {message}"
        );
    }
}
