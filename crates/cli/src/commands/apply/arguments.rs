//! What `ctxm apply` accepts (ADR-014), kept beside the command.

use clap::Args;

use crate::assignment::variable_value;

#[derive(Args)]
pub struct ApplyArguments {
    /// The template's name, `<name>@<version>`, or quoted `<name>(p1,p2)[@<version>]`; without
    /// one, the project's draft (`ctxm draft`) is applied. Without a version the template's latest
    /// is used.
    #[arg(value_name = "TEMPLATE[@VERSION]")]
    pub template: Option<String>,
    /// Apply preset(s) to this template instance (comma-separated or repeated; later wins).
    #[arg(
        short = 'p',
        long = "preset",
        value_name = "PRESET",
        requires = "template"
    )]
    pub presets: Vec<String>,
    /// Apply the template pinned to this library commit (4 to 40 hex digits; never a branch, a tag
    /// or a revision) instead of a version: the way to apply a template never released.
    #[arg(long, value_name = "ID", requires = "template")]
    pub commit: Option<String>,
    /// A value for one of the variables of the template (scoped to that instance) or of the
    /// draft's templates (project-wide, not saved to the draft), kept in the project's lock.
    /// Repeat for more (a later one wins).
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}
