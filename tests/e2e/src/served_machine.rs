//! A machine for the `server*.rs` tests: template `rust` (`update_sandbox`) applied to two
//! registered projects, `game` and `site`, then a library commit that changes the rules section
//! `game` edited, updated into `game` (left conflicted) but not into `site` (an update is
//! incoming there). `ctxm serve` runs on its home and library.

use std::path::PathBuf;

use crate::cli_sandbox::{exit_code, stderr_of};
use crate::server_sandbox::{encoded, Served};
use crate::update_all_sandbox::Machine;
use crate::update_sandbox::{claude_md, next_claude_md, FIRST_STYLE};

/// The conflicted project and the one with an update incoming.
pub const CONFLICTED: &str = "game";
pub const INCOMING: &str = "site";

/// The rules `game` wrote over the template's, and the library's next ones.
pub const LOCAL_RULES: &str = "Be careful.";
pub const NEXT_RULES: &str = "Be quick.";

pub struct ServedMachine {
    pub machine: Machine,
    pub server: Served,
}

impl ServedMachine {
    pub fn start() -> Self {
        let machine = Machine::with_projects(&[CONFLICTED, INCOMING]);
        let rendered_style = FIRST_STYLE.replace("{{ team }}", "core");
        machine.write(
            CONFLICTED,
            "CLAUDE.md",
            &claude_md(LOCAL_RULES, &rendered_style),
        );
        next_claude_md(&machine.sandbox, NEXT_RULES, FIRST_STYLE);
        let updated = machine.in_project(CONFLICTED, "y\n", &["update"]);
        assert_eq!(exit_code(&updated), 2, "{}", stderr_of(&updated));
        let server = Served::start(&machine.sandbox);
        Self { machine, server }
    }

    /// The project's absolute path as the registry lists it.
    pub fn project(&self, name: &str) -> PathBuf {
        self.machine.project(name)
    }

    /// `?project=<path>` for the named project, percent-encoded.
    pub fn project_query(&self, name: &str) -> String {
        let path = self.project(name);
        format!("?project={}", encoded(&path.to_string_lossy()))
    }
}
