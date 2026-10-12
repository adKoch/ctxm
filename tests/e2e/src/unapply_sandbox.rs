//! Projects for the `ctxm unapply` tests (TSK-036): the user's own `CLAUDE.md` and executable
//! `run.sh`, then template `team` applied through the binary. The apply merges a section into
//! `CLAUDE.md`, replaces `run.sh` and creates `notes.md`, so an unapply restores two files and
//! removes one. A test then edits the project and runs the command.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of};

const TEAM_TEMPLATE: &str = r#"[[entry]]
fragment = "team/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"

[[entry]]
fragment = "team/run.sh"
target = "run.sh"
merge-type = "replace"

[[entry]]
fragment = "team/notes.md"
target = "notes.md"
"#;

/// The user's `CLAUDE.md` before the apply.
pub const ORIGINAL_CLAUDE_MD: &str = "# Project\n\nMy notes.\n\n## Build\n\nRun make.\n";
/// The section the template adds to it.
pub const TEMPLATE_RULES: &str = "## Rules\n\nBe brief.\n";
/// The user's executable `run.sh` before the apply.
pub const ORIGINAL_RUN_SH: &str = "#!/bin/sh\nmake\n";

/// Template `team` committed and applied (answered `y`) onto the user's files.
pub fn applied_team() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("team", TEAM_TEMPLATE);
    sandbox.fragment("team/CLAUDE.md", TEMPLATE_RULES.as_bytes());
    sandbox.executable_fragment("team/run.sh", b"#!/bin/sh\ncargo build\n");
    sandbox.fragment("team/notes.md", b"# Notes\n");
    sandbox.commit();
    sandbox.project_file("CLAUDE.md", ORIGINAL_CLAUDE_MD.as_bytes());
    sandbox.project_file("run.sh", ORIGINAL_RUN_SH.as_bytes());
    make_executable(&sandbox, "run.sh");
    let output = sandbox.answering("y\n", &["apply", "team"]);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    sandbox
}

/// The user's edit where the template did not touch `CLAUDE.md`.
pub fn edit_own_part(sandbox: &ApplySandbox) {
    let edited = sandbox
        .read("CLAUDE.md")
        .replace("Run make.", "Run make all.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
}

/// The user's edit inside the template's section: it cannot be taken out cleanly.
pub fn edit_template_part(sandbox: &ApplySandbox) {
    let edited = sandbox
        .read("CLAUDE.md")
        .replace("Be brief.", "Be very brief.");
    sandbox.project_file("CLAUDE.md", edited.as_bytes());
}

pub fn make_executable(sandbox: &ApplySandbox, path: &str) {
    set_mode(sandbox, path, 0o755);
}

pub fn make_plain(sandbox: &ApplySandbox, path: &str) {
    set_mode(sandbox, path, 0o644);
}

fn set_mode(sandbox: &ApplySandbox, path: &str, mode: u32) {
    let file = sandbox.project().join(path);
    fs::set_permissions(file, fs::Permissions::from_mode(mode)).expect("mode set");
}

pub fn is_executable(sandbox: &ApplySandbox, path: &str) -> bool {
    let metadata = fs::metadata(sandbox.project().join(path)).expect("the file exists");
    metadata.permissions().mode() & 0o111 != 0
}

/// The registry of the sandbox's home, empty when there is none.
pub fn registry(sandbox: &ApplySandbox) -> String {
    let path = sandbox.home().join(".local/share/ctxm/registry.toml");
    fs::read_to_string(path).unwrap_or_default()
}
