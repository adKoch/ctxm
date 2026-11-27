//! What `ctxm template` accepts: writing a local template in ctxm (REQ-004 §3.1, ADR-019) and
//! releasing one at a version (REQ-010 §2.2). Kept beside the command, as `ctxm draft`'s are.

use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum TemplateCommand {
    /// Create a local template with no files yet.
    New(TemplateNewArguments),
    /// Add a file, or every file of a folder, to a local template, the content read from what you
    /// name; marks what can run code.
    Add(TemplateAddArguments),
    /// Release a local template at the version you name: shows what changed since its latest
    /// version (every file for a first release), asks first, then commits the released
    /// template.toml and tags that commit `<name>@<version>`.
    Release(TemplateReleaseArguments),
}

#[derive(clap::Args)]
pub struct TemplateNewArguments {
    /// The new template's name.
    pub name: String,
    /// Its description, in Markdown.
    #[arg(long, value_name = "TEXT")]
    pub description: Option<String>,
}

#[derive(clap::Args)]
pub struct TemplateAddArguments {
    /// The local template's name.
    pub template: String,
    /// The file whose content is stored, or a folder whose every file is, each targeted at its
    /// path in the folder; ctxm reads nothing else.
    #[arg(value_name = "FILE|FOLDER")]
    pub file: PathBuf,
    /// Where an apply writes the file, relative to the project (a file only, where it is needed).
    #[arg(long, value_name = "PATH")]
    pub target: Option<String>,
    /// How the file merges with the project's (such as markdown-merge, toml-override, replace);
    /// needed for a file. For a folder: the merge type of its files whose format has no default
    /// (replace if not given); Markdown, TOML and JSON files get their format's.
    #[arg(long, value_name = "TYPE")]
    pub merge_type: Option<String>,
    /// Fill the template's variables in when applying.
    #[arg(long)]
    pub render: bool,
    /// The fragment's path in the template's folder; the file's name by default (a file only).
    #[arg(long = "as", value_name = "PATH")]
    pub fragment: Option<String>,
}

#[derive(clap::Args)]
pub struct TemplateReleaseArguments {
    /// The local template's name.
    pub template: String,
    /// The version it gets: `x.y` or `x.y.z`, with an optional suffix of letters, digits, `-`
    /// and `.` (`2.1-b`). A version the template has, or one that reads as it, is refused.
    pub version: String,
    /// Show the review and the plan's identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Release without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}
