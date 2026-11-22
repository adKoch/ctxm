//! The command line: what `ctxm` accepts (ADR-014).

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::DraftCommand;
use crate::exit;

/// A library of combinable project files applied with format-aware merging.
#[derive(Parser)]
#[command(name = "ctxm", version, after_help = exit::help_text())]
pub struct Cli {
    /// Act on the project in this directory instead of the current one (as `git -C`).
    #[arg(short = 'C', global = true, value_name = "DIR")]
    pub project_directory: Option<PathBuf>,

    /// Print stable, tab-separated lines for scripts (format: docs/cli.md).
    #[arg(long, global = true)]
    pub porcelain: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Apply a template to the project, or without one its draft: shows what changes, marks what
    /// can run code, asks first.
    Apply(ApplyArguments),
    /// List the templates of the library.
    Templates,
    /// Show what a template would apply: its flattened entries, in order.
    Show {
        /// The template's name.
        template: String,
    },
    /// List the project's managed files: conflicted, or unchanged, modified or missing since ctxm
    /// wrote them.
    Status,
    /// Show local changes to managed files as a unified diff, from what ctxm wrote to the disk;
    /// or the incoming update, or a file's stored original.
    Diff(DiffArguments),
    /// Bring the library's newer version of the project's template (or, with `--all`, of every
    /// project using a template): keeps local edits, marks conflicts, shows what changes and asks
    /// first.
    Update(UpdateArguments),
    /// Take the project's template out (or, with a file, only that file): gives the original files
    /// back with your edits kept where they merge cleanly; shows what changes and asks first.
    Unapply(UnapplyArguments),
    /// Make a draft of the project's setup (templates and the project's own files) and see its
    /// result before anything is written; the draft lives in .ctxm/draft/.
    #[command(subcommand)]
    Draft(DraftCommand),
    /// Mark a conflicted file done, once you removed the conflict markers ctxm wrote.
    Resolve {
        /// The conflicted file, as a path relative to the project.
        file: String,
    },
    /// Write a local template in ctxm: create one, or add a file to one; each is one library
    /// commit.
    #[command(subcommand)]
    Template(TemplateCommand),
    /// Create or inspect the library.
    #[command(subcommand)]
    Library(LibraryCommand),
    /// Start the local web UI on 127.0.0.1: prints its address with this start's token and runs
    /// until stopped (Ctrl-C). Opens no browser.
    Serve {
        /// The port to listen on; 0 picks a free one.
        #[arg(long, default_value_t = 7400)]
        port: u16,
    },
    /// Show or change the user's settings.
    #[command(subcommand)]
    Config(ConfigCommand),
    /// Print ctxm's version, as `--version` does.
    Version,
}

#[derive(clap::Args)]
pub struct ApplyArguments {
    /// The template's name; without one, the project's draft (`ctxm draft`) is applied.
    pub template: Option<String>,
    /// A value for one of the template's variables; repeat for more (a later one wins).
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    #[arg(requires = "template")]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}

/// `--var name=value`, split at the first `=`; the core checks the name.
pub(crate) fn variable_value(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((name, value)) => Ok((name.to_string(), value.to_string())),
        None => Err("expected NAME=VALUE".to_string()),
    }
}

#[derive(clap::Args)]
pub struct DiffArguments {
    /// Show what you changed since ctxm wrote the files (the default).
    #[arg(long, conflicts_with = "incoming")]
    pub local: bool,
    /// Show what `ctxm update` would change on disk, from the files now to after the update.
    #[arg(long, conflicts_with = "original")]
    pub incoming: bool,
    /// Show the file's original, as it was before the first apply, against the file on disk:
    /// what `ctxm unapply --take-original <file>` gives back.
    #[arg(long, conflicts_with = "local", requires = "file")]
    pub original: bool,
    /// Only this file, as a path relative to the project.
    pub file: Option<String>,
}

#[derive(clap::Args)]
pub struct UnapplyArguments {
    /// Only this managed file, as a path relative to the project; the others stay managed.
    pub file: Option<String>,
    /// Only this template; the project's other templates stay, with their parts of shared
    /// files.
    #[arg(long, value_name = "NAME", conflicts_with_all = ["file", "take_original"])]
    pub template: Option<String>,
    /// Give the file back exactly as its original was before the first apply (content and
    /// executable flag), discarding your edits to it.
    #[arg(long)]
    pub take_original: bool,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}

#[derive(clap::Args)]
pub struct UpdateArguments {
    /// Update every project on this machine that uses this template, one after the other, each
    /// reviewed and asked; stops at the first one left with conflicts.
    #[arg(long, value_name = "TEMPLATE")]
    pub all: Option<String>,
    /// A value for one of the template's variables, kept for later updates; repeat for more.
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}

#[derive(Subcommand)]
pub enum TemplateCommand {
    /// Create a local template with no files yet.
    New(TemplateNewArguments),
    /// Add a file, or every file of a folder, to a local template, the content read from what you
    /// name; marks what can run code.
    Add(TemplateAddArguments),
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

#[derive(Subcommand)]
pub enum LibraryCommand {
    /// Create the library (a git repository with `local/templates` and `local/fragments`).
    Init,
}

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Set the library path in the config file; without a path, show the configured one.
    Library {
        /// Where the library lives.
        path: Option<PathBuf>,
    },
}
