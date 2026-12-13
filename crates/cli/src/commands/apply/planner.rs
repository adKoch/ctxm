//! Plans the template `ctxm apply <template>` names at the pin it names (REQ-010 A1.3, A1.4): its
//! latest release, a version or a commit. The core chooses the pin and plans; the library is
//! opened at its current commit, which the plan reads the unreleased parts of the whole from. The
//! pin the review, the write and the registry name is the one the plan records.

use std::collections::BTreeMap;

use ctxm_core::apply::{plan_applying_to, ApplyPlan, ApplyRequest, Applying, PinnedApply};
use ctxm_core::library::Library;
use ctxm_core::update::UpdatePlan;
use ctxm_library_git::GitLibrary;

use super::{project_builtins, COMMAND, SOURCE};
use crate::commands::confirmation::{self, THE_PROJECT};
use crate::commands::named::Named;
use crate::commands::status::project;
use crate::commands::ApplyArguments;
use crate::error::CliError;

pub struct Planner<'a> {
    library: &'a GitLibrary,
    pub arguments: &'a ApplyArguments,
    pub named: Named,
}

impl<'a> Planner<'a> {
    pub fn new(library: &'a GitLibrary, named: Named, arguments: &'a ApplyArguments) -> Self {
        Self {
            library,
            arguments,
            named,
        }
    }

    /// The project's first template, or one added to its templates. A name the library lacks, a
    /// template never released, a version it has no release of and a commit it lacks, or one the
    /// template is not in, are refused as `Named` refuses them.
    pub fn plan(&self) -> Result<Applying, CliError> {
        let empty = BTreeMap::new();
        let instance_values: BTreeMap<String, String> =
            self.arguments.values.iter().cloned().collect();
        let builtins = project_builtins()?;
        let commit = self.library.commit();
        let request = ApplyRequest {
            template: self.named.name(),
            source: SOURCE,
            commit: &commit,
            values: &empty,
            project: &builtins,
        };
        let pinned = PinnedApply {
            request,
            to: self.named.to.clone(),
            presets: self.named.presets().to_vec(),
            instance_values,
        };
        plan_applying_to(Library::of(self.library), &project(), &pinned)
            .map_err(|error| self.named.refused(&error))
    }

    /// The plan again after a `y`, when the first one was the project's first template.
    pub fn first(&self) -> Result<ApplyPlan, CliError> {
        match self.plan()? {
            Applying::First(plan) => Ok(plan),
            Applying::Added(_) => Err(another_kind_of_plan()),
        }
    }

    /// The plan again after a `y`, when the first one added a template.
    pub fn added(&self) -> Result<UpdatePlan, CliError> {
        match self.plan()? {
            Applying::Added(plan) => Ok(plan),
            Applying::First(_) => Err(another_kind_of_plan()),
        }
    }
}

/// The templates of the project changed while the question waited: the plan is another kind.
fn another_kind_of_plan() -> CliError {
    confirmation::refuse_changed_plan(THE_PROJECT, COMMAND)
}
