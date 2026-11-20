---
covers: [scripts/**, docs/scripts.md]
reviewed: 2026-11-20
---
# Scripts

The table of scripts is in `docs/scripts.md`; this page says when to run which.

- Every script re-enters `nix develop` by itself, so it works from a plain shell (`docs/setup.md`). Except
  `install.sh` (TSK-110): it only calls `nix build`, which brings its own toolchain, so entering the dev shell would
  add nothing but time.
- Logs and scratch files go to `.cache/` (ignored by git).
- Rust steps are skipped only in a checkout without `Cargo.toml`; with the workspace present none is skipped.
- `.claude/rules/clean-code.md` covers shell functions and the web UI's TypeScript too (TSK-019 review): at most 20
  lines, one function per commented section, error handling apart from the happy path.
- Web steps (TSK-019) live in `scripts/lib/web.sh` and run when `web/package.json` exists: build before the Rust
  build (the server serves `web/dist/`), lint and tests after the Rust ones (`web-toolchain.md`, `docs/web-ui.md`).

| When | Run |
|---|---|
| After any change (worker) | `scripts/check.sh`, the minimal tier |
| Only formatting wrong | `scripts/format.sh` |
| A wiki page changed | `scripts/check-wiki.sh` (it fails on a page without a one-sentence summary; `wiki-pages.md`) |
| The API contract changed | `scripts/check-api.sh` (`../server/api-contract.md`) |
| Tests only | `scripts/test.sh` (unit tests and golden vectors) |
| A dependency changed (`Cargo.lock`, `web/package-lock.json`) | `scripts/notices.sh`, then commit `THIRD-PARTY-NOTICES` (`packaging/README.md`) |
| A release binary | `nix build` (`packaging/README.md`) |
| `ctxm` on your `PATH` | `scripts/install.sh [folder]` (`packaging/README.md`) |

`scripts/check.sh` writes one log per step in `.cache/check/`; its last step, `check-notices`, fails until
`THIRD-PARTY-NOTICES` matches the locks. The full tier (end-to-end tests) is run by the
tester; see `../testing/tiers.md`.

- `--help` and `docs/cli.md` must agree: the exit-code lines come from one table in `crates/cli/src/exit.rs`, and
  `tests/e2e/tests/cli_templates.rs` fails when `docs/cli.md` lacks one of them. Change both together.

## Helpers, exit codes, budgets
- Shared helpers are in `scripts/lib/`: `common.sh` (`ensure_devshell`, `die`, `CACHE_DIR`), `web.sh` (the web steps), `notices.sh`. A script ends 0 on success and 1 through `die` (`error: ...` on stderr); `check.sh` counts failed steps and exits 1.
- No script has a time budget and none stops itself for running over: the 5-minute default (`.claude/rules/verification.md`) is kept by the size of the suites, not enforced; there is no budget exit code (reported as a gap).
- `check.sh` has one group, the whole tree: it does not select steps by changed files (`../testing/tiers.md`).

- **Rule (ADR-001):** commands are `scripts/*.sh` inside the Nix flake dev shell; `scripts/check.sh` runs the
  minimal tier.

See `.claude/rules/verification.md`.
