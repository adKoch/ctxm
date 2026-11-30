# 7K follow-ups
Proposed by: foundation-worker, task `REQ-010-7K-probe-tools`.

- Split `wiki/pages/testing/helper-tools.md` into a folder before 7M adds its row (at the word limit; `testing/` at 10 items). Main: before 7M.
- Move `store_path_pattern` and `quoted` out of `scripts/lib/default-shell-closures.sh` into a helper file of their own.
- Move `remove_stale_runs` out of `scripts/lib/advisories.sh` into a shared helper and have the probe tools call it.
- Give `scripts/probe-terminal-colour.sh` a run with stdout piped and stderr on the terminal.
- Docs: `docs/setup.md:24`, `wiki/pages/architecture/toolchain/README.md:58`, `nix/default-shell.nix` comment (script also started by the colour probe); `wiki/pages/testing/probes/cli-binary-probes/README.md:10-11` (hand recipe now a script); `tests/e2e/src/legacy_sandbox.rs` module comment and `release-fixtures.md` (name the probe); `script-budgets/extending.md` (`build_released_ctxm_before_budget`); `focused-tests.md:10` (7L nit 11).
