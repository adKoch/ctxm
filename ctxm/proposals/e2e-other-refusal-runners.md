# Fold other local refusal runners
Proposed by: inspector, task `REQ-010-7H-e2e-runners` r1.

Look at the local refusal runners under other names (`assert_refused` in `cli_template_folder.rs:24`, `cli_template_refusals.rs:21`, `cli_template_release_refusals.rs:34`; `refused_with` in `cli_update_refusals.rs:11`) for folding onto `expected_runs`; 7H's list named only `refused`.
