//! Projects for the tests of drafts and their values through the binary (REQ-011). The two runs
//! such a test makes, `ok` and `refused`, are in `expected_runs`.

use crate::apply_sandbox::ApplySandbox;
use crate::cli_sandbox::{exit_code, stderr_of};
use crate::expected_runs::ok;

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

/// `applied_own_part_reading_a_default` with the lock ctxm 0.7 wrote for it in place of today's.
/// Only the lock is 0.7's: the rest of `.ctxm/` is what today's binary wrote, unlike the
/// `legacy_sandbox` project, which holds no output of the binary.
pub fn own_part_locked_by_0_7() -> ApplySandbox {
    let (sandbox, commit) = applied_own_part_reading_a_default();
    let lock = OWN_PART_LOCK_OF_0_7.replace("{commit}", &commit);
    sandbox.project_file(LOCK_FILE, lock.as_bytes());
    sandbox
}

/// The lock ctxm 0.7 wrote for `applied_own_part_reading_a_default`, word for word: format 6,
/// which keeps no template defaults.
const OWN_PART_LOCK_OF_0_7: &str = r#"version = 6

[values]

[[templates]]
name = "engine"
source = "local"
commit = "{commit}"

[[files]]
path = "CLAUDE.md"
templates = ["engine", "."]
merge_type = "markdown-merge"
executable = false
base = true
base_executable = false
"#;

/// Takes `template`'s pin out of the project's draft, as a draft made before pins has none: the
/// template then follows the library, and the draft says so when the library moves on. A draft
/// left with no pin is in format 1, as ctxm writes one.
pub fn follow_the_library(sandbox: &ApplySandbox, template: &str) {
    let path = sandbox.project().join(DRAFT_FILE);
    let text = std::fs::read_to_string(&path).expect("the draft file");
    let header = format!("[pins.{template}]");
    assert!(
        text.lines().any(|line| line == header),
        "{header} in:\n{text}"
    );
    let kept = without_table(&text, &header);
    let written = match kept.contains("\n[pins.") {
        true => kept,
        false => kept.replacen("version = 2\n", "version = 1\n", 1),
    };
    std::fs::write(path, written).expect("the draft file is written");
}

/// `text` without the TOML table that starts at `header`.
fn without_table(text: &str, header: &str) -> String {
    let mut inside = false;
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| {
            inside = (inside && !line.is_empty() && !line.starts_with('[')) || *line == header;
            !inside
        })
        .collect();
    kept.join("\n") + "\n"
}
