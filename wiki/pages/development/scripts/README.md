---
covers: [scripts/**, docs/scripts.md]
reviewed: 2026-11-30
---
# Scripts

The table of scripts is `docs/scripts.md`; these pages say when to run which and what the scripts share.

| Item | What it covers |
|---|---|
| `when-to-run.md` | Which script to run in which situation; what `scripts/check.sh` writes |
| `helpers.md` | The shared helpers of `scripts/lib/`, exit codes and budgets in short |
| `focused-tests.md` | One crate, one test binary or one script test file alone through `scripts/test.sh`; how a form is added and what must not change |
| `form-refusals.md` | Which of the full run's refusals a focused form keeps whole or narrows, and how the next form decides |
| `probe-tools.md` | The probe scripts `scripts/probe-*.sh`: what one is, reading order, adding one and what must not change |
| `probe-runs.md` | What a probe tool starts under an empty environment, an argument that names a path, a path holding `=` |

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

## Adding a script
Where each part of a new script is written down:
- its entry lines and its budget: `../script-budgets/extending.md`;
- what it does: a row in the table of `docs/scripts.md`, its cache folder in that page's first paragraph, and a section
  there when it has options, output or refusals to describe;
- when to run it: a row in `when-to-run.md`;
- a new file of `scripts/lib/`: the list in `helpers.md`;
- a test file of its own: named in `scripts/lib/script-tests.sh` (`../../testing/script-tests/README.md`);
- a new form of `scripts/test.sh`: `focused-tests.md`; a probe tool: `probe-tools.md`;
- a tool for probes and tests: a row in the table of `../../testing/helper-tools/tools.md`.

See `.claude/rules/nix.md`.
