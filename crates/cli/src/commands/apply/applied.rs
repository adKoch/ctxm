//! What `ctxm apply` prints for its plan, whichever the core made: a project's first template
//! (`ApplyPlan`) or one added to its templates, planned as an update of the whole (`UpdatePlan`,
//! ADR-022 §2).

use ctxm_core::apply::ApplyPlan;
use ctxm_core::history::{AppliedTemplate, History, TemplateInstance};
use ctxm_core::library::PlanClashes;
use ctxm_core::update::UpdatePlan;

use super::session::ReviewedPlan;
use super::{added, review};
use crate::exit::ExitStatus;
use crate::output::Output;
use crate::porcelain;

pub trait AppliedPlan: ReviewedPlan {
    /// What the project records after the write.
    fn history(&self) -> &History;
    /// The clashes the plan warns of, or why they were not read.
    fn clashes(&self) -> &PlanClashes;
    /// The review before the question, for people or for scripts.
    fn review(&self, applied: &AppliedTemplate, output: &Output) -> Vec<String>;
    /// What is said after the write, for people.
    fn written(&self, applied: &AppliedTemplate) -> Vec<String>;
    /// Whether the write leaves conflicts to resolve (ADR-014: exit code 2).
    fn leaves_conflicts(&self) -> bool;

    /// The template instance the apply names, at the pin the plan records: the one source of the
    /// pin the review, the written line, the porcelain record and the registry name.
    fn applied(&self, instance: &TemplateInstance) -> &AppliedTemplate {
        let templates = &self.history().templates;
        let named = templates
            .iter()
            .find(|template| template.matches_instance(instance));
        named.expect("the plan records the template it applies")
    }

    fn written_status(&self) -> ExitStatus {
        if self.leaves_conflicts() {
            ExitStatus::Conflicts
        } else {
            ExitStatus::Ok
        }
    }
}

impl AppliedPlan for ApplyPlan {
    fn history(&self) -> &History {
        ApplyPlan::history(self)
    }

    fn clashes(&self) -> &PlanClashes {
        ApplyPlan::clashes(self)
    }

    fn review(&self, applied: &AppliedTemplate, output: &Output) -> Vec<String> {
        if output.is_porcelain() {
            return porcelain::apply_plan(self, applied);
        }
        review::lines(self, applied, output.stdout_style())
    }

    fn written(&self, applied: &AppliedTemplate) -> Vec<String> {
        vec![review::written(self, applied)]
    }

    fn leaves_conflicts(&self) -> bool {
        false
    }
}

impl AppliedPlan for UpdatePlan {
    fn history(&self) -> &History {
        UpdatePlan::history(self)
    }

    fn clashes(&self) -> &PlanClashes {
        UpdatePlan::clashes(self)
    }

    fn review(&self, applied: &AppliedTemplate, output: &Output) -> Vec<String> {
        if output.is_porcelain() {
            return porcelain::update_plan(self, applied);
        }
        added::lines(self, applied, output.stdout_style())
    }

    fn written(&self, applied: &AppliedTemplate) -> Vec<String> {
        added::written(self, applied)
    }

    fn leaves_conflicts(&self) -> bool {
        self.conflicted_files() > 0
    }
}
