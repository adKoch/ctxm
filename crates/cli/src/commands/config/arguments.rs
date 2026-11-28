//! What `ctxm config` accepts (ADR-014), kept beside the command.

use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Set the library path in the config file; without a path, show the configured one.
    Library {
        /// Where the library lives.
        path: Option<PathBuf>,
    },
}
