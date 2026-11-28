//! What `ctxm draft add <template>[@<version>] [--commit <id>]` refuses (REQ-010 §3, A1.4;
//! network-security rules 1, 3, 13): hostile names, versions and commits, and a template never
//! released. Each refusal exits 1 and leaves the project, `.ctxm/` included, as it was.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::{ok, refused};
use ctxm_e2e::released_templates::{commit_template, release_each, CODING_AS_ACCEPTED};

/// `coding` released as 2.1-a, 2.1-b and 2.0, and `nix` never released.
fn library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().exact();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "nix", "its first commit");
    sandbox
}

fn refusal(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let message = refused(sandbox, arguments);
    assert!(message.contains(reason), "{arguments:?}: {message}");
}

/// catches: a name with a missing, dot or malformed version part is read as a template.
#[test]
fn a_name_with_a_bad_version_part_is_refused() {
    let sandbox = library();
    for name in ["coding@", "coding@2.0@x", "coding@2"] {
        let reason = format!("template `{name}` does not exist; nothing was written");
        refusal(&sandbox, &["draft", "add", name], &reason);
    }
    let reason = "template name `coding@..` is refused: a path segment ends in a dot or a space";
    refusal(&sandbox, &["draft", "add", "coding@.."], reason);
}

/// catches: a name that leaves the library's templates, or a case variant, is added.
#[test]
fn a_name_that_is_a_path_or_unknown_is_refused() {
    let sandbox = library();
    let refusals = [
        ("../coding", "the path leaves its folder through `..`"),
        ("/etc/passwd", "the path is absolute"),
        ("CODING", "template `CODING` does not exist"),
        ("ghost", "template `ghost` does not exist"),
    ];
    for (name, reason) in refusals {
        refusal(&sandbox, &["draft", "add", name], reason);
    }
}

/// catches: a version never released, or a template never released, is added unpinned.
#[test]
fn a_version_without_a_release_and_a_template_never_released_are_refused() {
    let sandbox = library();
    refusal(&sandbox, &["draft", "add", "coding@9.9"], "9.9");
    refusal(&sandbox, &["draft", "add", "nix"], "`--commit <id>`");
}

/// catches: a branch, a tag or a revision, or a commit the library lacks, is held as a pin.
#[test]
fn a_commit_that_is_no_commit_id_or_is_unknown_is_refused() {
    let sandbox = library();
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    for hostile in ["HEAD~1", "main", "coding@2.0", "HEAD", unknown] {
        let arguments = ["draft", "add", "nix", "--commit", hostile];
        refusal(&sandbox, &arguments, "the library holds no commit");
    }
}

/// catches: a version and a commit together, one of them silently dropped.
#[test]
fn a_version_and_a_commit_together_are_refused() {
    let sandbox = library();
    let head = sandbox.library.head();
    let arguments = ["draft", "add", "coding@2.0", "--commit", &head];
    refusal(&sandbox, &arguments, "not both");
}

/// catches: a template added twice at two pins, the second silently replacing the first.
#[test]
fn a_template_already_in_the_draft_is_refused_at_any_version() {
    let sandbox = library();
    ok(&sandbox, &["draft", "add", "coding@2.0"]);
    refusal(
        &sandbox,
        &["draft", "add", "coding@2.1-a"],
        "is already in the draft",
    );
}
