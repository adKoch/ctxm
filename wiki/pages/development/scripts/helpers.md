---
covers: [scripts/lib/**, scripts/*.sh, docs/scripts.md]
reviewed: 2026-11-30
---
# Helpers, exit codes, budgets

What the scripts share: the helpers of `scripts/lib/`, how a script ends, and its time budget in short.

- Shared helpers, `scripts/lib/`: `common.sh` (`ensure_devshell`, `ensure_named_shell`, `die`, `CACHE_DIR`), `budget.sh`
  (`ensure_budget`, `run_within_budget`) with `budget-group.sh`, `budget-signals.sh` and `budget-run.sh`, `web.sh`,
  `notices.sh`, `advisories.sh`, `default-shell-evaluate.sh` and `default-shell-closures.sh` (the halves of
  `check-default-shell.sh`), `script-tests.sh` (names the script test files), `wiki-findings.sh` (the finders of
  `check-wiki.sh`, `../wiki-pages/checks.md`), `probe-runs.sh` (a probe tool's folder of its run, `make_run_folder`) and
  `released-ctxm.sh` (`build_released_ctxm`, `released_ctxm`: the `ctxm` of a release, built by the flake from its
  tag, before the budget; `probe-tools.md`), `release.sh` and `release-notes.mjs` (the steps and tag/changelog helper
  of `scripts/release.sh`; `docs/release.md`).
- A script ends 0 on success and 1 through `die` (`error: ...` on stderr); a failing tool's own code passes through,
  except 124, which becomes 1 (`docs/scripts.md`, Exit codes).
- Every script except `install.sh` has a time budget, 300 s by default (`CTXM_BUDGET_SECONDS`); over it, the script is
  stopped with everything it started and exits 1 (`../script-budgets/README.md`).
- `check.sh` has one group, the whole tree: it does not select steps by changed files (`../../testing/tiers.md`).
- A probe that signals a background job needs `set -m` (non-interactive bash starts it with INT ignored,
  `../git-work/agent-shell.md`).
