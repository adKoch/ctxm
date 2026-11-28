//! The command line: what `ctxm` accepts (ADR-014). The `draft` and `template` subcommands are
//! kept beside their commands (`commands/draft/arguments.rs`, `commands/template/arguments.rs`).

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::assignment::variable_value;
use crate::commands::{DraftCommand, TemplateCommand};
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
    /// Show what a template would apply: its flattened entries, in order, and its versions.
    Show {
        /// The template's name, or `<name>@<version>` for what that version would apply.
        #[arg(value_name = "TEMPLATE[@VERSION]")]
        template: String,
    },
    /// List the project's templates with their versions, warnings of the versions they are at
    /// (never released, a newer version, a link to an older one, two versions writing one entry),
    /// and the managed files: conflicted, or unchanged, modified or missing since ctxm wrote them.
    /// Exits 2 while a file is conflicted, else 0; 1 when a version's release moved or is gone.
    Status,
    /// Show local changes to managed files as a unified diff, from what ctxm wrote to the disk;
    /// or the incoming update, or a file's stored original.
    Diff(DiffArguments),
    /// Bring the library's newer version of the project's templates, one template alone (to its
    /// latest, a named version or a commit), or, with `--all`, of every project using a template:
    /// keeps local edits, marks conflicts, shows what changes and asks first.
    Update(UpdateArguments),
    /// Take the project's template out (or, with a file, only that file): gives the original files
    /// back with your edits kept where they merge cleanly; shows what changes and asks first.
    Unapply(UnapplyArguments),
    /// Make a draft of the project's setup (templates, the project's own files and variable
    /// values) and see its result before anything is written; the draft lives in .ctxm/draft/.
    #[command(subcommand)]
    Draft(DraftCommand),
    /// Mark a conflicted file done, once you removed the conflict markers ctxm wrote.
    Resolve {
        /// The conflicted file, as a path relative to the project.
        file: String,
    },
    /// Write a local template in ctxm: create one, add a file to one, or release it at a
    /// version; each is one library commit.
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
    /// The template's name, or `<name>@<version>` for one of its versions; without one, the
    /// project's draft (`ctxm draft`) is applied. Without a version the template's latest is used.
    #[arg(value_name = "TEMPLATE[@VERSION]")]
    pub template: Option<String>,
    /// Apply the template pinned to this library commit (4 to 40 hex digits; never a branch, a tag
    /// or a revision) instead of a version: the way to apply a template never released.
    #[arg(long, value_name = "ID", requires = "template")]
    pub commit: Option<String>,
    /// A value for one of the variables of the template, or of the draft's templates, kept in
    /// the project's lock; with the draft it wins over the draft's value for this apply and is not
    /// saved to the draft. Repeat for more (a later one wins).
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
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
    /// Update only this template, to its latest version: `<name>`, or `<name>@<version>` for
    /// that version (an older one is a downgrade, marked in the review). Without it every
    /// template of the project moves.
    #[arg(value_name = "TEMPLATE[@VERSION]", conflicts_with = "all")]
    pub template: Option<String>,
    /// Move the template to this library commit (4 to 40 hex digits; never a branch, a tag or a
    /// revision) instead of a version.
    #[arg(long, value_name = "ID", requires = "template")]
    pub commit: Option<String>,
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
pub enum LibraryCommand {
    /// Create the library (a git repository with `local/templates` and `local/fragments`).
    Init,
    /// List what the library says about its versions: a template never released, one with changes
    /// since its latest version, one linking an older version of another, one that cannot be read.
    /// Exits 0 when the library was read, whatever it lists; 1 when it cannot be read.
    Status,
}

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Set the library path in the config file; without a path, show the configured one.
    Library {
        /// Where the library lives.
        path: Option<PathBuf>,
    },
}
