//! The `ctxm` command. Subcommands arrive with later tasks; for now it answers `--version` and
//! `--help`.

use clap::Parser;

/// A library of combinable project files applied with format-aware merging.
#[derive(Parser)]
#[command(name = "ctxm", version)]
struct Cli {}

fn main() {
    Cli::parse();
}
