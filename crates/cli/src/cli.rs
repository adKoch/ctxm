//! The command line: what `ctxm` accepts (ADR-014).

use std::path::PathBuf;

use clap::{Parser, Subcommand};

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
    /// List the templates of the library.
    Templates,
    /// Show what a template would apply: its flattened entries, in order.
    Show {
        /// The template's name.
        template: String,
    },
    /// List the project's managed files: unchanged, modified or missing since ctxm wrote them.
    Status,
    /// Show local changes to managed files as a unified diff, from what ctxm wrote to the disk.
    Diff(DiffArguments),
    /// Create or inspect the library.
    #[command(subcommand)]
    Library(LibraryCommand),
    /// Show or change the user's settings.
    #[command(subcommand)]
    Config(ConfigCommand),
}

#[derive(clap::Args)]
pub struct DiffArguments {
    /// Show what you changed since ctxm wrote the files (the default).
    #[arg(long, conflicts_with = "incoming")]
    pub local: bool,
    /// Show what an update would bring (comes with `ctxm update`).
    #[arg(long)]
    pub incoming: bool,
    /// Only this managed file, as a path relative to the project.
    pub file: Option<String>,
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
