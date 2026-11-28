# e2e-one-ok-runner-name
Proposed by: inspector (4M r1) and problem-solver (4M fix round 1), task `REQ-010-4M-e2e-helpers`.

Inspector: "Proposed: rename one of the two shared `ok` helpers (`json_sandbox::ok`, which answers `y`, and `expected_runs::ok`, which uses an empty stdin), and fold the `m07_*` copies into one of them. Two shared functions with one name and different stdin are easy to swap by mistake."
Also (inspector): "Proposed: give the library's fragment path one owner (for example `library_repo::fragment_path`) ..." — done in 4M fix round 1.

Added by problem-solver, task `REQ-010-4E-cli-update` (fix round 1): "replace the local `succeeded` helpers in
`tests/e2e/tests/cli_apply_json.rs`, `cli_template.rs` and `cli_template_folder.rs` with `expected_runs::ok`. They have
the same body (empty stdin, exit 0), and replacing them is outside 4E's files."

Added by inspector, task `REQ-010-4E-cli-update` (round 2): "move the remaining local `refused(sandbox, arguments,
reason)` helpers in `tests/e2e/tests/cli_draft_refusals.rs:27`, `cli_draft_values.rs:11` and `cli_unapply_refusals.rs:15`
onto `expected_runs::refused_despite_yes`, or a shared form of it, because they repeat the shared refusal runner that 4E
now has."
