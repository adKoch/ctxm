//! What `ctxm diff` accepts (ADR-014), kept beside the command.

use clap::Args;

#[derive(Args)]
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
