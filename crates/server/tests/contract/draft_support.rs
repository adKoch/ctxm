//! Projects with several templates and a draft for the draft and several-template tests: the
//! library holds `game-code` and `nix`, both writing `CLAUDE.md`; the project's own part of
//! `CLAUDE.md` comes from `project.md`. Built through the `ctxm` binary, as a user would.

use ctxm_e2e::apply_sandbox::{identifier_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::{exit_code, stderr_of, stdout_of};
use ctxm_e2e::draft_sandbox::follow_the_library;
use ctxm_e2e::server_sandbox::{encoded, Served};

pub const GAME_CODE: &str = "game-code";
pub const NIX: &str = "nix";

const GAME_CODE_TOML: &str =
    "[[entry]]\nfragment = \"game.md\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n";
const NIX_TOML: &str =
    "[[entry]]\nfragment = \"nix.md\"\ntarget = \"CLAUDE.md\"\nmerge-type = \"markdown-merge\"\n";

/// The library with both templates, and the owner's own part in the project (not yet drafted).
pub fn library() -> ApplySandbox {
    library_in(ApplySandbox::empty())
}

fn library_in(sandbox: ApplySandbox) -> ApplySandbox {
    sandbox.template(GAME_CODE, GAME_CODE_TOML);
    sandbox.template(NIX, NIX_TOML);
    sandbox.fragment("game.md", b"# Game\n\nGame rules.\n");
    sandbox.fragment("nix.md", b"# Nix\n\nUse nix.\n");
    sandbox.commit();
    sandbox.project_file("project.md", b"# Project\n\nOur project.\n");
    sandbox
}

/// `game-code` applied and registered; no draft.
pub fn game_code_applied() -> ApplySandbox {
    game_code_applied_in(library())
}

fn game_code_applied_in(sandbox: ApplySandbox) -> ApplySandbox {
    let applied = sandbox.answering("y\n", &["apply", GAME_CODE]);
    assert_eq!(exit_code(&applied), 0, "{}", stderr_of(&applied));
    sandbox
}

/// `game-code` applied, then a draft adding `nix` and the project's own `CLAUDE.md` part.
pub fn drafted() -> ApplySandbox {
    drafted_in(game_code_applied())
}

/// As `drafted`, with the library's commits signed at a fixed second, so their ids are the same
/// on every run (`object_ids` needs them so).
pub fn drafted_at_a_fixed_second() -> ApplySandbox {
    let library = library_in(ApplySandbox::empty().signing_at_a_fixed_second());
    drafted_in(game_code_applied_in(library))
}

fn drafted_in(sandbox: ApplySandbox) -> ApplySandbox {
    ok(&sandbox, &["draft", "add", NIX]);
    follow_the_library(&sandbox, NIX);
    ok(&sandbox, &own_file());
    sandbox
}

/// The draft applied: `game-code`, `nix` and the project's own part of `CLAUDE.md`.
pub fn applied_together() -> ApplySandbox {
    let sandbox = drafted();
    let identifier = identifier_of(&sandbox.run(&["apply", "--dry-run"]));
    ok(&sandbox, &["apply", "--yes", &identifier]);
    sandbox
}

fn own_file() -> [&'static str; 5] {
    ["draft", "add-file", "project.md", "--target", "CLAUDE.md"]
}

/// Runs `ctxm` in the project; it must exit 0. Returns stdout.
pub fn ok(sandbox: &ApplySandbox, arguments: &[&str]) -> String {
    let output = sandbox.run(arguments);
    assert_eq!(exit_code(&output), 0, "{}", stderr_of(&output));
    stdout_of(&output)
}

/// `?project=<path>` as the registry lists the project.
pub fn project_query(sandbox: &ApplySandbox) -> String {
    let project = std::fs::canonicalize(sandbox.project()).expect("the project exists");
    format!("?project={}", encoded(&project.to_string_lossy()))
}

/// `operation` (`/projects/status`, ...) asked for the sandbox's project.
pub fn ask(
    server: &Served,
    sandbox: &ApplySandbox,
    operation: &str,
) -> ctxm_e2e::server_sandbox::Reply {
    server.get(&format!("{operation}{}", project_query(sandbox)))
}
