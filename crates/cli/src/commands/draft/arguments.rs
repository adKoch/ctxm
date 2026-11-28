//! What `ctxm draft` accepts (ADR-014). Kept beside the command so `cli.rs` stays one screen of
//! the other commands.

use std::path::PathBuf;

use clap::Subcommand;

use crate::assignment::variable_value;

#[derive(Subcommand)]
pub enum DraftCommand {
    /// Add a template at the end of the draft's templates, pinned to its latest version, a version or a
    /// commit; starts a draft from the project when there is none.
    Add(DraftAddArguments),
    /// Take a template out of the draft.
    Remove {
        /// The template's name.
        template: String,
    },
    /// Add a file of the project's own to the draft, its content read from the file you name; it
    /// goes on top of the templates' parts. A target the draft already has gets the new content.
    AddFile(DraftAddFileArguments),
    /// Take one of the project's own files out of the draft.
    RemoveFile {
        /// The target, as `draft add-file` named it.
        target: String,
    },
    /// Give one of the templates' variables a value on the draft, which wins over the template's
    /// default; a value already set is replaced. Starts a draft from the project when there is
    /// none.
    SetVar {
        /// The variable and its value, split at the first `=`.
        #[arg(value_name = "NAME=VALUE", value_parser = variable_value)]
        assignment: (String, String),
    },
    /// Take a value out of the draft, so the template's default applies again.
    RemoveVar {
        /// The variable's name.
        name: String,
    },
    /// List every file applying the draft would write, or show one with each line marked by where
    /// it comes from; or write them into a folder. Writes nothing in the project.
    Show(DraftShowArguments),
    /// Throw the draft away; the project and its applied setup stay as they are.
    Drop,
}

#[derive(clap::Args)]
pub struct DraftAddFileArguments {
    /// The file whose content is stored in the draft; ctxm reads nothing else.
    pub file: PathBuf,
    /// Where an apply writes it, relative to the project (never inside .ctxm/).
    #[arg(long, value_name = "PATH")]
    pub target: String,
    /// How it merges with the templates' parts and the file on disk (such as markdown-merge,
    /// replace); the format's default if not given.
    #[arg(long, value_name = "TYPE")]
    pub merge_type: Option<String>,
    /// Fill the project's values in when applying.
    #[arg(long)]
    pub render: bool,
}

#[derive(clap::Args)]
pub struct DraftShowArguments {
    /// Only this resulting file, every line marked by where it comes from.
    #[arg(conflicts_with = "out")]
    pub file: Option<String>,
    /// Write every resulting file into this folder (new or empty, outside the project) instead.
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
}

#[derive(clap::Args)]
pub struct DraftAddArguments {
    /// The template's name, or `<name>@<version>` for one of its versions; without a version
    /// its latest is used.
    #[arg(value_name = "TEMPLATE[@VERSION]")]
    pub template: String,
    /// Pin the template to this library commit (4 to 40 hex digits; never a branch, a tag or a
    /// revision) instead of a version: the way to add a template never released.
    #[arg(long, value_name = "ID")]
    pub commit: Option<String>,
}
