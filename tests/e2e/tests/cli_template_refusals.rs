//! What `ctxm template new` and `ctxm template add` refuse (TSK-083): exit 1 with the reason, and
//! the library exactly as it was.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of};
use ctxm_e2e::library_repo::manifest_path;

/// A library holding the template `notes` with one file, and a project with `CLAUDE.md`.
fn sandbox() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template(
        "notes",
        "[[entry]]\nfragment = \"notes/CLAUDE.md\"\ntarget = \"CLAUDE.md\"\n",
    );
    sandbox.fragment("notes/CLAUDE.md", b"# Stored\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", b"# Notes\n");
    sandbox
}

/// Runs the command and checks it is refused with `reason`, leaving the library as it was.
fn assert_refused(sandbox: &ApplySandbox, arguments: &[&str], reason: &str) {
    let head = sandbox.library.head();
    let files = sandbox.library.working_tree_files();
    let status = sandbox.library.status_lines();
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    let stderr = stderr_of(&output);
    assert!(stderr.contains(reason), "{arguments:?}: {stderr}");
    assert_eq!(sandbox.library.head(), head);
    assert_eq!(sandbox.library.working_tree_files(), files);
    assert_eq!(sandbox.library.status_lines(), status);
}

/// `template add <template> <file> --target <target> --merge-type <merge type> --as x.md`.
fn add(entry: [&str; 4]) -> Vec<&str> {
    let [template, file, target, merge_type] = entry;
    let arguments = ["template", "add", template, file, "--target", target];
    let options = ["--merge-type", merge_type, "--as", "x.md"];
    [&arguments[..], &options[..]].concat()
}

#[test]
fn a_taken_or_malformed_name_is_refused() {
    let sandbox = sandbox();
    assert_refused(&sandbox, &["template", "new", "notes"], "already exists");
    assert_refused(&sandbox, &["template", "new", "../x"], "is refused");
}

#[test]
fn a_missing_or_unreadable_file_is_refused() {
    let sandbox = sandbox();
    let missing = add(["notes", "missing.md", "a.md", "replace"]);
    assert_refused(&sandbox, &missing, "\"missing.md\" does not exist");
}

/// A missing path is named before the options a file needs (TSK-117).
#[test]
fn a_missing_path_is_named_whatever_the_options() {
    let sandbox = sandbox();
    let arguments = ["template", "add", "notes", "./no-such-thing"];
    assert_refused(&sandbox, &arguments, "\"./no-such-thing\" does not exist");
}

/// A folder's files keep their paths in it (TSK-109); a file needs both.
#[test]
fn a_folder_with_target_or_a_file_without_target_or_merge_type_is_refused() {
    let sandbox = sandbox();
    let folder = add(["notes", ".", "a.md", "replace"]);
    assert_refused(&sandbox, &folder, "--target and --as place one file");
    let no_merge_type = ["template", "add", "notes", "CLAUDE.md", "--target", "a.md"];
    let needs = "adding a file needs --target and --merge-type";
    assert_refused(&sandbox, &no_merge_type, needs);
    let no_target = [
        "template",
        "add",
        "notes",
        "CLAUDE.md",
        "--merge-type",
        "replace",
    ];
    assert_refused(&sandbox, &no_target, needs);
}

#[test]
fn a_target_inside_git_or_an_unknown_merge_type_is_refused() {
    let sandbox = sandbox();
    let inside_git = add(["notes", "CLAUDE.md", ".git/hooks/x", "replace"]);
    assert_refused(&sandbox, &inside_git, "`.git`");
    let unknown = add(["notes", "CLAUDE.md", "a.md", "bogus"]);
    assert_refused(&sandbox, &unknown, "unknown merge type `bogus`");
}

#[test]
fn a_template_that_is_not_local_is_refused() {
    let sandbox = sandbox();
    let arguments = add(["other", "CLAUDE.md", "a.md", "replace"]);
    assert_refused(&sandbox, &arguments, "template `other` does not exist");
}

#[test]
fn a_fragment_the_template_already_has_is_not_replaced() {
    let sandbox = sandbox();
    let arguments = ["template", "add", "notes", "CLAUDE.md", "--target", "B.md"];
    let options = ["--merge-type", "replace"];
    let arguments = [&arguments[..], &options[..]].concat();
    assert_refused(
        &sandbox,
        &arguments,
        "already has the fragment `notes/CLAUDE.md`",
    );
}

/// A new file inside a folder fragment would be delivered by that folder's entry too.
#[test]
fn a_file_inside_a_folder_the_template_uses_is_refused() {
    let sandbox = sandbox();
    sandbox.template(
        "skills",
        "[[entry]]\nfragment = \"skills/all\"\ntarget = \".claude/skills\"\n",
    );
    sandbox.fragment("skills/all/a.md", b"# A\n");
    sandbox.commit();
    let arguments = ["template", "add", "skills", "CLAUDE.md", "--target", "y.sh"];
    let options = ["--merge-type", "replace", "--as", "all/x.sh"];
    let arguments = [&arguments[..], &options[..]].concat();
    let reason = "would land in the folder `skills/all`";
    assert_refused(&sandbox, &arguments, reason);
}

#[test]
fn uncommitted_work_in_the_library_is_kept() {
    let sandbox = sandbox();
    let manifest = &manifest_path("notes");
    sandbox.library.write(manifest, b"# my edit\n");
    let arguments = add(["notes", "CLAUDE.md", "a.md", "replace"]);
    assert_refused(&sandbox, &arguments, "not committed");
    let kept = std::fs::read(sandbox.library.path().join(manifest)).unwrap();
    assert_eq!(kept, b"# my edit\n");
}

/// Every apply would refuse the pair, so the save refuses it first (TSK-101).
#[test]
fn a_merge_type_the_target_cannot_use_is_refused() {
    let sandbox = sandbox();
    let arguments = add(["notes", "CLAUDE.md", "CLAUDE.md", "append"]);
    let reason = "the markdown handler does not support the merge type `append`";
    assert_refused(&sandbox, &arguments, reason);
}
