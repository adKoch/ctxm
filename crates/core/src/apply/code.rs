//! Which changes can run code and must be marked in every review (ADR-008). Names are compared
//! ignoring ASCII letter case, as a case-insensitive file system opens `.ENVRC` as `.envrc`.

use std::fmt;

/// Why a file can run code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeRisk {
    /// The file is written with its executable bit set.
    Executable,
    /// direnv runs `.envrc` when the shell enters the folder.
    Envrc,
    /// `.mcp.json` names MCP servers, commands Claude Code starts.
    McpServers,
    /// `.claude/settings.json` or `settings.local.json`: hooks and permissions.
    ClaudeSettings,
    /// The content starts with `#!`: a script.
    Script,
    /// A `.git` file or anything inside a `.git` folder: hooks and config (`core.hooksPath`)
    /// run commands.
    GitFolder,
}

impl fmt::Display for CodeRisk {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Executable => "executable file",
            Self::Envrc => "direnv runs .envrc",
            Self::McpServers => "MCP servers run commands",
            Self::ClaudeSettings => "Claude Code settings: hooks and permissions",
            Self::Script => "script (starts with #!)",
            Self::GitFolder => "inside .git: hooks and config run commands",
        })
    }
}

/// Every reason the file at `path`, written with `content` and `executable`, can run code: the
/// marks every review shows (an apply, an update, a resolution with content).
pub fn risks_of(path: &str, content: &[u8], executable: bool) -> Vec<CodeRisk> {
    let checks = [
        (executable, CodeRisk::Executable),
        (named(path, ".envrc"), CodeRisk::Envrc),
        (named(path, ".mcp.json"), CodeRisk::McpServers),
        (is_claude_settings(path), CodeRisk::ClaudeSettings),
        (starts_with_shebang(content), CodeRisk::Script),
        (is_in_git_folder(path), CodeRisk::GitFolder),
    ];
    checks
        .into_iter()
        .filter_map(|(applies, risk)| applies.then_some(risk))
        .collect()
}

fn named(path: &str, name: &str) -> bool {
    file_name(path).eq_ignore_ascii_case(name)
}

fn is_claude_settings(path: &str) -> bool {
    let mut segments = path.rsplit('/');
    let name = segments.next().unwrap_or_default();
    let folder = segments.next().unwrap_or_default();
    let is_settings = ["settings.json", "settings.local.json"]
        .iter()
        .any(|settings| name.eq_ignore_ascii_case(settings));
    is_settings && folder.eq_ignore_ascii_case(".claude")
}

/// A byte-order mark before `#!` stops the kernel from running the file, but an editor or a
/// later apply may drop it, so it is looked past.
fn starts_with_shebang(content: &[u8]) -> bool {
    let content = content
        .strip_prefix("\u{feff}".as_bytes())
        .unwrap_or(content);
    content.starts_with(b"#!")
}

/// A `.git` file counts too: it can point git at another folder, hooks included.
fn is_in_git_folder(path: &str) -> bool {
    let mut segments = path.split('/');
    segments.any(|segment| segment.eq_ignore_ascii_case(".git"))
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
