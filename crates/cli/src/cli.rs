//! The command line: what `ctxm` accepts (ADR-014). What each command takes is kept beside it
//! (`commands/<command>/arguments.rs`); this file lists the commands.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::assignment::variable_value;
use crate::commands::{
    ApplyArguments, ConfigCommand, DiffArguments, DraftCommand, LibraryCommand, TemplateCommand,
    UnapplyArguments, UpdateArguments,
};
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
        /// The template's name, `<name>@<version>`, or quoted `<name>(p1,p2)[@<version>]`.
        #[arg(value_name = "TEMPLATE[@VERSION]")]
        template: String,
        /// Apply preset(s) when rendering format-2 targets (comma-separated or repeated; later wins).
        #[arg(short = 'p', long = "preset", value_name = "PRESET")]
        presets: Vec<String>,
        /// A variable value for rendering format-2 targets (repeat for more; a later one wins).
        #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
        values: Vec<(String, String)>,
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
