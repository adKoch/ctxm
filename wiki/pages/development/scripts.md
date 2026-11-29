---
covers: [scripts/**, docs/scripts.md]
reviewed: 2026-11-27
---
# Scripts

The table of scripts is `docs/scripts.md`; this page says when to run which.

- Every script re-enters `nix develop` by itself, so it works from a plain shell (`docs/setup.md`), then takes its
  time budget (`script-budgets/README.md`). Except `install.sh`: it only calls `nix build`, which brings its own
  toolchain, so entering the dev shell would add nothing but time; it has no budget.
- Logs and scratch files go to `.cache/`, ignored by git.
- Rust steps are skipped only in a checkout without `Cargo.toml`; with the workspace present none is skipped.
- `.claude/rules/clean-code.md` covers shell functions and the web UI's TypeScript too: at most 20
  lines, one function per commented section, error handling apart from the happy path.
- Web steps (TSK-019) live in `scripts/lib/web.sh` and run when `web/package.json` exists: build before the Rust
  build (the server serves `web/dist/`), lint and tests after the Rust ones (`web/README.md`, `docs/web-ui.md`).
- Lint and format also cover the scripts' own files, `.mjs` and stand-ins included (`web/script-checks.md`).

| When | Run |
|---|---|
| After any change (worker) | `scripts/check.sh`, the minimal tier |
| Only formatting wrong | `scripts/format.sh` |
| A wiki page changed | `scripts/check-wiki.sh` (it fails on a page without a one-sentence summary; `wiki-pages.md`) |
| The API contract changed | `scripts/check-api.sh` (`../server/api-contract.md`) |
| `flake.nix`, `nix/` or `flake.lock` changed | `scripts/check-default-shell.sh`, also a step of `check.sh` (`../architecture/toolchain/default-shell-check.md`) |
| Before any commit | `scripts/check-hidden-characters.sh`, also a step of `check.sh`: no raw bidirectional or zero-width character (where it reads: `docs/scripts.md`); write the escape's text instead |
| Tests only | `scripts/test.sh` (unit tests, golden vectors, the scripts' Node tests, the web UI's tests) |
| A dependency changed (`Cargo.lock`, `web/package-lock.json`) | `scripts/notices.sh`, then commit `THIRD-PARTY-NOTICES` (`packaging/README.md`); then `scripts/audit.sh` |
| A review, a milestone test, the final test | `scripts/audit.sh`, the dependency audit; not a step of `check.sh` (`../security/audit/README.md`) |
| The advisory data is old (the start of a release, before a release candidate) | `scripts/update-advisories.sh`, then `scripts/audit.sh`, then commit `flake.lock` as `../security/audit/accepted-advisories/adding.md` says |
| The web UI in a real browser (a milestone) | `scripts/browser-check.sh [driver ...]`, outside `check.sh` (`../web-ui/checks/browser-drivers/README.md`) |
| A release binary | `nix build` (`packaging/README.md`) |
| `ctxm` on your `PATH` | `scripts/install.sh [folder]` (`packaging/README.md`) |

`scripts/check.sh` writes one log per step in `.cache/check/` and prints each step's time and the time it was
allowed; its step `check-notices` fails until
`THIRD-PARTY-NOTICES` matches the locks. The full tier (end-to-end tests) is run by the
tester; see `../testing/tiers.md`.

- `--help` and `docs/cli.md` must agree: the exit-code lines come from one table in `crates/cli/src/exit.rs`, and
  `tests/e2e/tests/cli_templates.rs` fails when `docs/cli.md` lacks one of them. Change both together.

## Helpers, exit codes, budgets
- Shared helpers, `scripts/lib/`: `common.sh` (`ensure_devshell`, `ensure_named_shell`, `die`, `CACHE_DIR`), `budget.sh`
  (`ensure_budget`, `run_within_budget`) with `budget-group.sh`, `budget-signals.sh` and `budget-run.sh`, `web.sh`,
  `notices.sh`, `advisories.sh`, `default-shell-evaluate.sh` and `default-shell-closures.sh` (the halves of
  `check-default-shell.sh`), `script-tests.sh` (names the script test files).
- A script ends 0 on success and 1 through `die` (`error: ...` on stderr); a failing tool's own code passes through,
  except 124, which becomes 1 (`docs/scripts.md`, Exit codes).
- Every script except `install.sh` has a time budget, 300 s by default (`CTXM_BUDGET_SECONDS`); over it, the script is
  stopped with everything it started and exits 1 (`script-budgets/README.md`).
- `check.sh` has one group, the whole tree: it does not select steps by changed files (`../testing/tiers.md`).
- A probe that signals a background job needs `set -m` (non-interactive bash starts it with INT ignored,
  `git-work/agent-shell.md`).

- **Rule (ADR-001):** commands are `scripts/*.sh` inside the Nix flake dev shell; `scripts/check.sh` runs the
  minimal tier.

See `.claude/rules/nix.md`.
