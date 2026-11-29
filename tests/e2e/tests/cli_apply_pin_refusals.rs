//! What `ctxm apply <template>[@<version>] [--commit <id>]` refuses (REQ-010 §3, A1.4;
//! network-security rules 1, 3, 13): hostile names, versions and commits, a template never
//! released, and a plan made before the library moved. Each refusal exits 1 and writes nothing,
//! in the project or the home, though a Yes was ready.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::expected_runs::{agreed, refused_despite_yes};
use ctxm_e2e::released_templates::{
    commit_template, release_each, release_template, TemplateRelease, CODING_AS_ACCEPTED,
};

/// `coding` released as 2.1-a, 2.1-b and 2.0, and `nix` never released.
fn library() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().exact();
    release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "nix", "its first commit");
    sandbox
}

/// catches: a name with a missing, dot or malformed version part is read as a template.
#[test]
fn a_name_with_a_bad_version_part_is_refused() {
    let sandbox = library();
    for name in ["coding@", "coding@2.0@x", "coding@2"] {
        let reason = format!("template `{name}` does not exist; nothing was written");
        refused_despite_yes(&sandbox, &["apply", name], &reason);
    }
    let reason = "template name `coding@..` is refused: a path segment ends in a dot or a space";
    refused_despite_yes(&sandbox, &["apply", "coding@.."], reason);
}

/// catches: the hint on why `@` did not read as a version is lost.
#[test]
fn the_refusal_says_when_a_last_part_is_no_version() {
    refused_despite_yes(
        &library(),
        &["apply", "coding@2.0@x"],
        "only when what follows its last `@` is a version",
    );
}

/// catches: a name that leaves the library's templates, or a case variant, is applied.
#[test]
fn a_name_that_is_a_path_or_unknown_is_refused() {
    let sandbox = library();
    let refusals = [
        ("../coding", "the path leaves its folder through `..`"),
        ("/etc/passwd", "the path is absolute"),
        ("coding/../nix", "the path leaves its folder through `..`"),
        ("CODING", "template `CODING` does not exist"),
        ("ghost", "template `ghost` does not exist"),
    ];
    for (name, reason) in refusals {
        refused_despite_yes(&sandbox, &["apply", name], reason);
    }
}

/// catches: a version the template was never released at is applied as some other state.
#[test]
fn a_version_the_template_has_no_release_of_is_refused() {
    refused_despite_yes(&library(), &["apply", "coding@9.9"], "9.9");
}

/// catches: a template never released is applied as the library is now, unpinned.
#[test]
fn a_template_never_released_is_refused_naming_the_way_out() {
    let sandbox = library();
    refused_despite_yes(&sandbox, &["apply", "nix"], "`ctxm template release`");
    refused_despite_yes(&sandbox, &["apply", "nix"], "`--commit <id>`");
}

/// catches: a branch, a tag or a revision taken as a commit pin, so the pin could move.
#[test]
fn a_commit_that_is_no_commit_id_is_refused() {
    let sandbox = library();
    for hostile in ["HEAD~1", "main", "coding@2.0", "HEAD", "../x"] {
        refused_despite_yes(
            &sandbox,
            &["apply", "nix", "--commit", hostile],
            &format!("template `nix`: the library holds no commit `{hostile}`"),
        );
    }
}

/// catches: a commit nobody has in the library is pinned.
#[test]
fn a_commit_the_library_lacks_is_refused() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    refused_despite_yes(
        &library(),
        &["apply", "nix", "--commit", id],
        &format!("template `nix`: the library holds no commit `{id}`"),
    );
}

/// catches: a version and a commit together, one of them silently dropped.
#[test]
fn a_version_and_a_commit_together_are_refused() {
    let sandbox = library();
    let head = sandbox.library.head();
    refused_despite_yes(
        &sandbox,
        &["apply", "coding@2.0", "--commit", &head],
        "not both",
    );
}

/// catches: `--commit` without a template is read as the draft's apply.
#[test]
fn a_commit_needs_a_template() {
    refused_despite_yes(
        &library(),
        &["apply", "--commit", "abcd"],
        "required arguments were not provided: <TEMPLATE[@VERSION]>",
    );
}

/// catches: the same template applied again at another version, as if it were new.
#[test]
fn a_template_applied_already_is_refused() {
    let sandbox = library();
    agreed(&sandbox, &["apply", "coding@2.0"]);
    refused_despite_yes(&sandbox, &["apply", "coding@2.1-a"], "is already applied");
}

/// catches: a plan identifier from before a new release written after it.
#[test]
fn an_identifier_from_before_a_new_release_is_refused() {
    let sandbox = library();
    let dry = sandbox.run(&["apply", "coding", "--dry-run"]);
    let identifier = identifier_of(&dry);
    let newer = TemplateRelease {
        template: "coding",
        version: "3.0",
        released_at: 900,
    };
    release_template(&sandbox.library, &newer);

    refused_despite_yes(
        &sandbox,
        &["apply", "coding", "--yes", &identifier],
        "changed since the dry run",
    );
}
