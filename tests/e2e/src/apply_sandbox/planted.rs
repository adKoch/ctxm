//! Runs of an `ApplySandbox` after something was planted at a path of the run's process id
//! (`crate::planted_run`).

use std::process::Output;

use super::ApplySandbox;
use crate::planted_run::{run_after_planting, shell_becoming_ctxm};

impl ApplySandbox {
    /// Runs `ctxm -C <project> <arguments>` with `answers` as stdin and `HOME` set, after
    /// `plant` was called with the run's process id.
    pub fn answering_after_planting(
        &self,
        answers: &str,
        arguments: &[&str],
        plant: impl FnOnce(u32),
    ) -> Output {
        let mut command = self.prepared(shell_becoming_ctxm(), &self.project, arguments);
        command.env("HOME", self.sandbox.home());
        run_after_planting(command, plant, answers)
    }
}
