---
covers: [flake.nix, flake.lock, .envrc, scripts/update-advisories.sh, scripts/audit.sh, scripts/browser-check.sh, scripts/check.sh]
reviewed: 2026-11-27
---
# Updating the pins and setting up

How a tool or the advisory data is updated, which script enters which shell, and what direnv loads; the rule is
`.claude/rules/nix.md` and the shells are in `shells.md`.

## Updating
Tools: `nix flake update nixpkgs` in a change of its own (a plain `nix flake update` moves the advisory pins too),
then `scripts/check.sh`, which enters only the default shell. A commit that edits `flake.nix` carries its
`flake.lock`. A new tool or a version bump is the owner's decision. Nix sees tracked files only: `git add` a new
file before a step that needs it (`../../development/web/gotchas.md`).

The advisory data alone: `scripts/update-advisories.sh`, then `scripts/audit.sh`, a change of its own unless the new
data brings a finding (`../../security/audit/accepted-advisories/adding.md`; the audit:
`../../security/audit/README.md`).
When Nix cannot reach GitHub it answers a GitHub input from its saved copy and exits 0, so the refresh asks each
upstream first and refuses a lock that does not pin the answer. Nix refuses an input whose content differs from its
locked hash.

## Which script enters which shell
| Script | Shell |
|---|---|
| `scripts/check.sh`, `build.sh`, `test.sh`, `lint.sh`, `format.sh`, `update-advisories.sh` | default |
| `scripts/audit.sh` | `audit`, by `ensure_named_shell audit` |
| `scripts/browser-check.sh` | `browser`, by `ensure_named_shell browser` |

`scripts/check-default-shell.sh` runs in the default shell and enters no other.

## Setup
`docs/setup.md`: Nix with flakes, then any script; `.envrc` (`use flake`) is optional for direnv and loads only the
default shell. `use flake` watches only `flake.nix` and `flake.lock`; `.envrc` adds `nix/` as a folder (`watch_dir`,
direnv 2.26.0 or later), `web/package.json` and `web/package-lock.json`, before it for nix-direnv's cache (which
counts every watched file from 2.5.0 on), since a script in a stale shell runs on without a sign (`ensure_devshell`
returns at
`CTXM_DEVSHELL=1`).
