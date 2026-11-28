//! `ctxm apply --yes <identifier>` of a draft whose templates are all pinned (REQ-010 D8): the
//! library moving on a commit changes nothing the draft reads, yet the identifier no longer
//! names the plan, and the refusal says why.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::expected_runs::{ok, refused_despite_yes};
use ctxm_e2e::released_templates::{commit_template, release_each, CODING_AS_ACCEPTED};

/// catches: an all-pinned draft's `--yes` is refused after a library commit with no reason.
#[test]
fn a_yes_after_a_library_commit_says_why_the_pinned_draft_changed() {
    let sandbox = ApplySandbox::empty();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    commit_template(&sandbox.library, "nix", "an unrelated commit");

    refused_despite_yes(
        &sandbox,
        &["apply", "--yes", &identifier],
        "every template of the draft is pinned, so it reads nothing new",
    );
}
