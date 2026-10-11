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
    /// Create or inspect the library.
    #[command(subcommand)]
    Library(LibraryCommand),
    /// Show or change the user's settings.
    #[command(subcommand)]
    Config(ConfigCommand),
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
