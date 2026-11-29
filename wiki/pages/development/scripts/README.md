---
covers: [scripts/**, docs/scripts.md]
reviewed: 2026-11-29
---
# Scripts

The table of scripts is `docs/scripts.md`; these pages say when to run which and what the scripts share.

| Item | What it covers |
|---|---|
| `when-to-run.md` | Which script to run in which situation; what `scripts/check.sh` writes |
| `helpers.md` | The shared helpers of `scripts/lib/`, exit codes and budgets in short |
| `focused-tests.md` | One crate, one test binary or one script test file alone through `scripts/test.sh`; how a form is added and what must not change |

- Every script re-enters `nix develop` by itself, so it works from a plain shell (`docs/setup.md`), then takes its
  time budget (`../script-budgets/README.md`). Except `install.sh`: it only calls `nix build`, which brings its own
  toolchain, so entering the dev shell would add nothing but time; it has no budget.
- Logs and scratch files go to `.cache/`, ignored by git.
- Rust steps are skipped only in a checkout without `Cargo.toml`; with the workspace present none is skipped.
- `.claude/rules/clean-code.md` covers shell functions and the web UI's TypeScript too: at most 20
  lines, one function per commented section, error handling apart from the happy path.
- Web steps (TSK-019) live in `scripts/lib/web.sh` and run when `web/package.json` exists: build before the Rust
  build (the server serves `web/dist/`), lint and tests after the Rust ones (`../web/README.md`, `docs/web-ui.md`).
- Lint and format also cover the scripts' own files, `.mjs` and stand-ins included (`../web/script-checks.md`).

- **Rule (ADR-001):** commands are `scripts/*.sh` inside the Nix flake dev shell; `scripts/check.sh` runs the
  minimal tier.

See `.claude/rules/nix.md`.
