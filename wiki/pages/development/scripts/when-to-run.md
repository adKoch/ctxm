---
covers: [scripts/*.sh, docs/scripts.md]
reviewed: 2026-11-30
---
# When to run which script

The situation each script is for; what a script does is in `docs/scripts.md`.

| When | Run |
|---|---|
| After any change (worker) | `scripts/check.sh`, the minimal tier |
| Only formatting wrong | `scripts/format.sh` |
| A wiki page changed | `scripts/check-wiki.sh`: it fails on a page without a one-sentence summary, a long line, a `covers:` entry that matches no file (a file a page covers moved or deleted) and a page the code names that is gone (`../wiki-pages/README.md`) |
| The API contract changed | `scripts/check-api.sh` (`../../server/api-contract.md`) |
| `flake.nix`, `nix/` or `flake.lock` changed | `scripts/check-default-shell.sh`, also a step of `check.sh` (`../../architecture/toolchain/default-shell-check.md`) |
| Before any commit | `scripts/check-hidden-characters.sh`, also a step of `check.sh`: no raw bidirectional or zero-width character (where it reads: `docs/scripts.md`); write the escape's text instead |
| Tests only | `scripts/test.sh` (unit tests, golden vectors, the scripts' Node tests, the web UI's tests) |
| One crate or one test binary | `scripts/test.sh --crate <crate> [--test <binary>]` (`focused-tests.md`) |
| One test file of `scripts/` | `scripts/test.sh --script <file>`, by its name in `scripts/lib/script-tests.sh` (`focused-tests.md`) |
| A dependency changed (`Cargo.lock`, `web/package-lock.json`) | `scripts/notices.sh`, then commit `THIRD-PARTY-NOTICES` (`../packaging/README.md`); then `scripts/audit.sh` |
| A review, a milestone test, the final test | `scripts/audit.sh`, the dependency audit; not a step of `check.sh` (`../../security/audit/README.md`) |
| The advisory data is old (the start of a release, before a release candidate) | `scripts/update-advisories.sh`, then `scripts/audit.sh`, then commit `flake.lock` as `../../security/audit/accepted-advisories/adding.md` says |
| The web UI in a real browser (a milestone) | `scripts/browser-check.sh [driver ...]`, outside `check.sh` (`../../web-ui/checks/browser-drivers/README.md`) |
| A text of the 0.7 project fixture (`tests/e2e/src/legacy_sandbox.rs`) is about to change, and after | `scripts/probe-0.7-project.sh`: the fixture against what ctxm 0.7.0 leaves; a probe, outside `check.sh` (`probe-tools.md`) |
| What `ctxm` paints on a terminal, with `NO_COLOR`, through a pipe | `scripts/probe-terminal-colour.sh [ctxm arguments]`; a probe, outside `check.sh` (`probe-tools.md`) |
| A text must hold a character it may not show raw (a bidirectional control, a zero-width space) | `scripts/write-code-point.sh <file> <line> <code point>`: the character from its hex code point, since a tool input turns `\uXXXX` into the character (`docs/scripts.md`, Writing a code point) |
| A command's `--help` or the exit codes in `docs/cli.md` changed | `scripts/test.sh --crate ctxm-e2e --test cli_templates`: the exit-code lines come from one table in `crates/cli/src/exit.rs`, and the test fails when `docs/cli.md` lacks one of them; change both together (`../../cli/output-and-exit-codes/README.md`) |
| A release binary | `nix build` (`../packaging/README.md`) |
| `ctxm` on your `PATH` | `scripts/install.sh [folder]` (`../packaging/README.md`) |
| Preparing or publishing a tagged release | `scripts/release.sh <tag> [options]` (`docs/release.md`, `../packaging/README.md`) |

`scripts/check.sh` writes one log per step in `.cache/check/` and prints each step's time and the time it was
allowed; its step `check-notices` fails until
`THIRD-PARTY-NOTICES` matches the locks. The full tier (end-to-end tests) is run by the
tester; see `../../testing/tiers.md`.
