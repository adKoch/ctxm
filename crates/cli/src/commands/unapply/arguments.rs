//! What `ctxm unapply` accepts (ADR-014), kept beside the command.

use clap::Args;

#[derive(Args)]
pub struct UnapplyArguments {
    /// Only this managed file, as a path relative to the project; the others stay managed.
    pub file: Option<String>,
    /// Only this template instance (`<name>` or quoted `<name>(p1,p2)`); the project's other
    /// templates stay, with their parts of shared files.
    #[arg(long, value_name = "NAME", conflicts_with_all = ["file", "take_original"])]
    pub template: Option<String>,
    /// Select a preset instance to unapply (comma-separated or repeated; later wins).
    #[arg(
        short = 'p',
        long = "preset",
        value_name = "PRESET",
        requires = "template"
    )]
    pub presets: Vec<String>,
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
