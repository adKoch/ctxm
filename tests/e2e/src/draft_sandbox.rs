//! Projects for the tests of drafts and their values through the binary (REQ-011), and the two
//! runs such a test makes: a step that must succeed (`ok`) and a refusal that must leave the
//! project as it was (`refused`).

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of, stdout_of};

/// Where a project keeps its draft.
pub const DRAFT_FILE: &str = ".ctxm/draft/draft.toml";
pub const LOCK_FILE: &str = ".ctxm/ctxm.lock";

/// Template `rules`: a rendered CLAUDE.md naming the team, `core` unless a value says otherwise.
const RULES: &str = r#"[variables]
team = "core"

[[entry]]
fragment = "rules.md"
target = "CLAUDE.md"
render = true
"#;

/// Template `engine`: declares `engine`, `godot` by default, and adds a section to CLAUDE.md.
const ENGINE: &str = r#"[variables]
engine = "godot"

[[entry]]
fragment = "engine.md"
target = "CLAUDE.md"
merge-type = "markdown-merge"
"#;

/// The owner's CLAUDE.md before anything is applied.
pub const OWN_CLAUDE_MD: &str = "# Mine\n\nMy notes.\n";
/// The project's own part of CLAUDE.md as applied: `engine` filled by the template's default.
pub const OWN_PART_RENDERED: &str = "# Project\n\nBuilt with godot.\n";

/// A library with `rules`, whose CLAUDE.md names the team, and a draft holding it.
pub fn drafted_rules() -> ApplySandbox {
    let sandbox = ApplySandbox::empty();
    sandbox.template("rules", RULES);
    sandbox.fragment("rules.md", b"Team: {{ team }}\n");
    sandbox.commit();
    ok(&sandbox, &["draft", "add", "rules"]);
    sandbox
}

/// The owner's CLAUDE.md with a draft applied: template `engine` and the project's own part of
/// CLAUDE.md, rendered, reading `{{ engine }}`, which only the template's default fills (the
/// project has no value for it). Returns the sandbox and the library commit it is pinned to.
pub fn applied_own_part_reading_a_default() -> (ApplySandbox, String) {
    let sandbox = ApplySandbox::empty();
    sandbox.template("engine", ENGINE);
    sandbox.fragment("engine.md", b"# Engine\n\nFrom the template.\n");
    let commit = sandbox.commit();
    sandbox.project_file("CLAUDE.md", OWN_CLAUDE_MD.as_bytes());
    sandbox.project_file("own-part.md", b"# Project\n\nBuilt with {{ engine }}.\n");
    ok(&sandbox, &["draft", "add", "engine"]);
    let own_part = ["draft", "add-file", "own-part.md", "--target", "CLAUDE.md"];
    ok(&sandbox, &[&own_part[..], &["--render"]].concat());
    let applied = sandbox.answering("y\n", &["apply"]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    (sandbox, commit)
}

/// Runs `ctxm` in the project with an empty stdin; it must exit 0. Returns stdout.
pub fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// Runs `ctxm` in the project with an empty stdin: it must exit 1 and leave every file of the
/// project, `.ctxm/` included, as it was. Returns stderr.
pub fn refused(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let before = sandbox.snapshot();

    let output = sandbox.run(arguments);

    assert_eq!(exit_code(&output), 1, "{arguments:?}");
    assert_eq!(sandbox.snapshot(), before, "{arguments:?}");
    stderr_of(&output)
}
