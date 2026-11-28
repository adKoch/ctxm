//! What `ctxm apply` and `ctxm draft add` refuse when `--commit` names a commit the library has
//! but the template is not in it (REQ-010 A1.4, D7; network-security rules 3, 13): a name the
//! library lacks, a case variant, and a template added after that commit. Each refusal exits 1,
//! names the template, and leaves the home and the library as they were though a Yes was ready.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::expected_runs::refused_despite_yes;
use ctxm_e2e::released_templates::{commit_template, release_each, CODING_AS_ACCEPTED};

/// `coding` released as 2.1-a, 2.1-b and 2.0, then `nix` committed and never released; with the
/// commit of `coding`'s first release, from before `nix` existed.
fn library() -> (ApplySandbox, String) {
    let sandbox = ApplySandbox::empty().exact();
    let releases = release_each(&sandbox.library, &CODING_AS_ACCEPTED);
    commit_template(&sandbox.library, "nix", "its first commit");
    let before_nix = releases.first().expect("coding is released").clone();
    (sandbox, before_nix)
}

const COMMANDS: [&[&str]; 2] = [&["apply"], &["draft", "add"]];

fn refused_at(sandbox: &ApplySandbox, command: &[&str], pin: (&str, &str), reason: &str) {
    let (name, commit) = pin;
    let arguments = [command, &[name, "--commit", commit]].concat();
    refused_despite_yes(sandbox, &arguments, reason);
}

/// catches: `apply ghost --commit <head>` or `draft add ghost --commit <head>` accepted, or
/// refused without saying nothing was written, as the commit exists though the template does not.
#[test]
fn a_name_the_library_lacks_at_a_real_commit_is_refused() {
    let (sandbox, _) = library();
    let head = sandbox.library.head();
    let reason = "template `ghost` does not exist; nothing was written";
    for command in COMMANDS {
        refused_at(&sandbox, command, ("ghost", &head), reason);
    }
}

/// catches: a case variant of a template's name taken as the template at a commit pin.
#[test]
fn a_case_variant_at_a_real_commit_is_refused() {
    let (sandbox, _) = library();
    let head = sandbox.library.head();
    let reason = "template `CODING` does not exist; nothing was written";
    for command in COMMANDS {
        refused_at(&sandbox, command, ("CODING", &head), reason);
    }
}

/// catches: a template pinned at a commit from before it existed, read as some other state.
#[test]
fn a_template_absent_at_the_commit_is_refused() {
    let (sandbox, before_nix) = library();
    let reason = "template `nix` does not exist; nothing was written";
    for command in COMMANDS {
        refused_at(&sandbox, command, ("nix", &before_nix), reason);
    }
}

/// catches: the apply's refusal of a name the commit lacks losing the hint on why `@` did not
/// read as a version, which the same name without `--commit` gives.
#[test]
fn the_refusal_at_a_commit_says_when_a_last_part_is_no_version() {
    let (sandbox, _) = library();
    let head = sandbox.library.head();
    let reason = "only when what follows its last `@` is a version";
    for command in COMMANDS {
        refused_at(&sandbox, command, ("coding@2.0@x", &head), reason);
    }
}
