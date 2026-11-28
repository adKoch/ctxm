//! One registered project's turn: its heading, the checks that flag it, then `ctxm update`'s
//! flow in its folder. The project becomes the current directory, as `-C` makes it for one
//! update, so the update, its builtins and its messages are those of `ctxm -C <project> update`.

use std::path::Path;

use ctxm_core::history::load_history;
use ctxm_core::library::escaped;

use super::summary::Ending;
use crate::commands::status::{broken_history, project};
use crate::commands::update::planner::applied_named;
use crate::commands::update::turn::Turn;
use crate::commands::update::working_tree::{working_tree, WorkingTree};
use crate::commands::update::Run;
use crate::error::CliError;
use crate::output::Output;
use crate::porcelain;

/// How the project's turn ended; a failure is reported here and ends it as `Failed`.
pub fn visit(run: &Run, template: &str, path: &str) -> Ending {
    match update_project(run, template, path) {
        Ok(ending) => ending,
        Err(error) => {
            run.output.report_error(&error);
            Ending::Failed
        }
    }
}

fn update_project(run: &Run, template: &str, path: &str) -> Result<Ending, CliError> {
    print_heading(run.output, path)?;
    let folder = Path::new(path);
    if !folder.is_dir() {
        return skip(run.output, Ending::Missing);
    }
    std::env::set_current_dir(folder).map_err(|error| CliError::io("change to", folder, &error))?;
    let Some(history) = load_history(&project()).map_err(broken_history)? else {
        return skip(run.output, Ending::NotManaged);
    };
    let Some(applied) = applied_named(history, template) else {
        return skip(run.output, Ending::NotUsing);
    };
    let notices = notices(run.output, path);
    let turn = Turn {
        notices: &notices,
        project: Some(path),
    };
    Ok(Ending::after(run.update(applied, &turn)?))
}

fn print_heading(output: &Output, path: &str) -> Result<(), CliError> {
    if output.is_porcelain() {
        return output.line(&porcelain::project(path));
    }
    let heading = format!("project {}", escaped(path));
    output.line("")?;
    output.line(&output.stdout_style().bold(&heading))
}

/// Flagged, not an error: people read why; scripts find the word in the `outcome` record.
fn skip(output: &Output, ending: Ending) -> Result<Ending, CliError> {
    if !output.is_porcelain() {
        output.line(&format!("Skipped: {}.", ending.reason()))?;
    }
    Ok(ending)
}

/// The warning printed after the project's review, before its question.
fn notices(output: &Output, path: &str) -> Vec<String> {
    match (working_tree(Path::new(path)), output.is_porcelain()) {
        (WorkingTree::Committed, _) => Vec::new(),
        (WorkingTree::Uncommitted, true) => vec![porcelain::uncommitted(path)],
        (WorkingTree::Uncommitted, false) => vec![
            "warning: this project has uncommitted changes in git: commit them first if you want \
             to undo this update with git"
                .to_string(),
        ],
        (WorkingTree::Unknown(_), true) => vec![porcelain::unknown_working_tree(path)],
        (WorkingTree::Unknown(reason), false) => vec![format!(
            "warning: cannot tell whether this project has uncommitted changes in git: {}",
            escaped(&reason)
        )],
    }
}
