//! What `ctxm update` accepts (ADR-014), kept beside the command.

use clap::Args;

use crate::assignment::variable_value;

#[derive(Args)]
pub struct UpdateArguments {
    /// Update only this template instance, to its latest version: `<name>`, `<name>@<version>`,
    /// or quoted `<name>(p1,p2)[@<version>]` (an older version is a downgrade, marked in the
    /// review). Without it every template instance of the project moves.
    #[arg(value_name = "TEMPLATE[@VERSION]", conflicts_with = "all")]
    pub template: Option<String>,
    /// Select a preset instance to update (comma-separated or repeated; later wins).
    #[arg(
        short = 'p',
        long = "preset",
        value_name = "PRESET",
        requires = "template"
    )]
    pub presets: Vec<String>,
    /// Move the template to this library commit (4 to 40 hex digits; never a branch, a tag or a
    /// revision) instead of a version.
    #[arg(long, value_name = "ID", requires = "template")]
    pub commit: Option<String>,
    /// Update every project on this machine that uses this template, one after the other, each
    /// reviewed and asked; stops at the first one left with conflicts.
    #[arg(long, value_name = "TEMPLATE")]
    pub all: Option<String>,
    /// A value for one of the template's variables (scoped to the instance when a template is
    /// named, else project-wide), kept for later updates; repeat for more.
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}
