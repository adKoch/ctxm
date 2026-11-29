# e2e-run-with-planted

Proposed by: problem-solver, task v0.8-pre-rc-fixes (report 1).

Proposed: a shared `run_with_planted`-style helper in `tests/e2e/src/cli_sandbox.rs` (run ctxm via `sh -c 'read; exec'` to learn its pid first), so registry staged-path abuse cases can also run through the binary (`apply`), not just in unit tests.
