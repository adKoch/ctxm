//! What `ctxm library` accepts (ADR-014), kept beside the command.

use clap::Subcommand;

#[derive(Subcommand)]
pub enum LibraryCommand {
    /// Create the library (a git repository with `local/templates` and `local/fragments`).
    Init,
    /// List what the library says about its versions: a template never released, one with changes
    /// since its latest version, one linking an older version of another, one that cannot be read.
    /// Exits 0 when the library was read, whatever it lists; 1 when it cannot be read.
    Status,
}
