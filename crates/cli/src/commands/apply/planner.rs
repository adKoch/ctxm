//! Plans the template `ctxm apply <template>` names at the pin it names (REQ-010 A1.3, A1.4): its
//! latest release, a version or a commit. The core chooses the pin and plans; the library is
//! opened at its current commit, which the plan reads the unreleased parts of the whole from.

use std::collections::BTreeMap;

use ctxm_core::apply::{plan_applying_to, ApplyPlan, ApplyRequest, Applying, PinnedApply};
use ctxm_core::history::AppliedTemplate;
use ctxm_core::library::Library;
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::GitLibrary;

use super::named::Named;
use super::{project_builtins, SOURCE};
use crate::cli::ApplyArguments;
use crate::commands::status::project;
use crate::error::CliError;

pub struct Planner<'a> {
    library: &'a GitLibrary,
    pub arguments: &'a ApplyArguments,
    named: Named,
    /// The template with the pin the core chose: what the history will record.
    pub applied: AppliedTemplate,
}

impl<'a> Planner<'a> {
    /// Chooses the pin; a name the library lacks, a template never released, a version it has
    /// no release of and a commit it lacks are refused before anything is planned.
    pub fn open(
        library: &'a GitLibrary,
        named: Named,
        arguments: &'a ApplyArguments,
    ) -> Result<Self, CliError> {
        let pin = named.chosen_pin(library)?;
        let applied = AppliedTemplate {
            name: named.name.clone(),
            source: SOURCE.to_string(),
            pin,
        };
        Ok(Self {
            library,
            arguments,
            named,
            applied,
        })
    }

    /// The project's first template, or one added to its templates.
    pub fn plan(&self) -> Result<Applying, CliError> {
        let values: BTreeMap<String, String> = self.arguments.values.iter().cloned().collect();
        let builtins = project_builtins()?;
        let commit = self.library.commit();
        let request = ApplyRequest {
            template: &self.applied.name,
            source: &self.applied.source,
            commit: &commit,
            values: &values,
            project: &builtins,
        };
        let pinned = PinnedApply {
            request,
            to: self.named.to.clone(),
        };
        plan_applying_to(Library::of(self.library), &project(), &pinned)
            .map_err(|error| CliError::Failed(error.to_string()))
    }

    /// The plan again after a `y`, when the first one was the project's first template.
    pub fn first(&self) -> Result<ApplyPlan, CliError> {
        match self.plan()? {
            Applying::First(plan) => Ok(plan),
            Applying::Added(_) => Err(changed_while_asked()),
        }
    }

    /// The plan again after a `y`, when the first one added a template.
    pub fn added(&self) -> Result<UpdatePlan, CliError> {
        match self.plan()? {
            Applying::Added(plan) => Ok(plan),
            Applying::First(_) => Err(changed_while_asked()),
        }
    }
}

/// The templates of the project changed while the question waited: the plan is another kind.
fn changed_while_asked() -> CliError {
    CliError::Failed(
        "the project changed while the question was asked; nothing was written. Run `ctxm apply` \
         again to review the new plan"
            .to_string(),
    )
}
