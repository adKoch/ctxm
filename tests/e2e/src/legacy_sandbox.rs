//! A project as ctxm 0.7 left it, for tests of what a later ctxm does with it (REQ-010 §2.8):
//! templates `coding` and `nix` (`released_templates`) applied at one library commit, `coding`
//! merged into the user's own `coding.md`.
//!
//! The lock (version 6, one commit for all templates) and the registry (version 1) are kept here
//! as the text 0.7 wrote. The managed and rendered files are built from `text_of`, the text of
//! the templates' fragments: `nix.md` is the fragment, `coding.md` the user's text, an empty line
//! and the fragment, which is what 0.7's Markdown merge made of them. Nothing goes through the
//! binary or the core of the day, which write their own newest forms, so this project stays
//! 0.7's whatever they become.
//!
//! No test holds this to 0.7, which the flake does not build. It was compared, byte for byte,
//! with what the released `ctxm 0.7.0` left after `apply coding` and `apply nix` in a project
//! holding `OWN_CODING_MD`; compare again before changing a text here.

use std::fs;

use crate::apply_sandbox::ApplySandbox;
use crate::released_templates::{commit_template, target_of, text_of};

/// The user's `coding.md` before 0.7 applied `coding` onto it; an unapply restores it.
pub const OWN_CODING_MD: &str = "# Mine\n\nKept.\n";

/// The state both templates were in when 0.7 applied them: no release existed.
pub const STATE_AT_0_7: &str = "ctxm 0.7";

const LOCK: &str = r#"version = 6

[values]

[[templates]]
name = "coding"
source = "local"
commit = "{commit}"

[[templates]]
name = "nix"
source = "local"
commit = "{commit}"

[[files]]
path = "coding.md"
templates = ["coding"]
merge_type = "markdown-merge"
executable = false
base = true
base_executable = false

[[files]]
path = "nix.md"
templates = ["nix"]
merge_type = "markdown-merge"
executable = false
base = false
"#;

/// The project of an `ApplySandbox` as 0.7 left it after `apply coding` and `apply nix`, pinned
/// to the library's head, with neither template released. Its commits are signed at a fixed
/// second, so their ids are the same on every run.
pub fn locked_by_0_7() -> ApplySandbox {
    let sandbox = ApplySandbox::empty().signing_at_a_fixed_second();
    commit_template(&sandbox.library, "coding", STATE_AT_0_7);
    let pinned = commit_template(&sandbox.library, "nix", STATE_AT_0_7);
    write_managed_files(&sandbox);
    write_history(&sandbox, &pinned);
    write_registry(&sandbox);
    sandbox
}

fn write_managed_files(sandbox: &ApplySandbox) {
    sandbox.project_file(&target_of("coding"), merged_coding_md().as_bytes());
    sandbox.project_file(&target_of("nix"), nix_md().as_bytes());
}

/// `.ctxm/` as 0.7 filled it: the lock, what it rendered and the user's file from before.
fn write_history(sandbox: &ApplySandbox, pinned: &str) {
    let lock = LOCK.replace("{commit}", pinned);
    sandbox.project_file(".ctxm/ctxm.lock", lock.as_bytes());
    sandbox.project_file(".ctxm/base/coding.md", OWN_CODING_MD.as_bytes());
    sandbox.project_file(".ctxm/rendered/coding.md", merged_coding_md().as_bytes());
    sandbox.project_file(".ctxm/rendered/nix.md", nix_md().as_bytes());
}

/// The home's registry, where 0.7 listed the project under each template (`update --all`): the
/// folder as the system names it, every symlink on the way resolved (a temporary folder is often
/// behind one).
fn write_registry(sandbox: &ApplySandbox) {
    let file = sandbox.registry_file();
    let resolved = fs::canonicalize(sandbox.project()).expect("the project folder");
    let project = resolved.to_str().expect("a UTF-8 path");
    let registry =
        format!("version = 1\n\n[templates]\ncoding = [\"{project}\"]\nnix = [\"{project}\"]\n");
    fs::create_dir_all(file.parent().expect("the data folder")).expect("folders");
    fs::write(file, registry).expect("written");
}

/// The user's text with the section `coding` added below it.
fn merged_coding_md() -> String {
    format!("{OWN_CODING_MD}\n{}", text_of("coding", STATE_AT_0_7))
}

fn nix_md() -> String {
    text_of("nix", STATE_AT_0_7)
}
