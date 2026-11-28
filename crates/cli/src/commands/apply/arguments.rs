//! What `ctxm apply` accepts (ADR-014), kept beside the command.

use clap::Args;

use crate::assignment::variable_value;

#[derive(Args)]
pub struct ApplyArguments {
    /// The template's name, or `<name>@<version>` for one of its versions; without one, the
    /// project's draft (`ctxm draft`) is applied. Without a version the template's latest is used.
    #[arg(value_name = "TEMPLATE[@VERSION]")]
    pub template: Option<String>,
    /// Apply the template pinned to this library commit (4 to 40 hex digits; never a branch, a tag
    /// or a revision) instead of a version: the way to apply a template never released.
    #[arg(long, value_name = "ID", requires = "template")]
    pub commit: Option<String>,
    /// A value for one of the variables of the template, or of the draft's templates, kept in
    /// the project's lock; with the draft it wins over the draft's value for this apply and is not
    /// saved to the draft. Repeat for more (a later one wins).
    #[arg(long = "var", value_name = "NAME=VALUE", value_parser = variable_value)]
    pub values: Vec<(String, String)>,
    /// Show the plan and its identifier; write nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Write without asking, only if the plan is still the one a `--dry-run` printed.
    #[arg(long, value_name = "IDENTIFIER")]
    pub yes: Option<String>,
}
