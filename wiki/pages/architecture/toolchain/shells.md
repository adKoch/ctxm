---
covers: [flake.nix, flake.lock, scripts/lib/common.sh, scripts/check-default-shell.sh]
reviewed: 2026-11-20
---
# Shells for large downloads

The `audit` and `browser` dev shells keep Chromium and the advisory data out of the default shell; this page says
what each holds, when it downloads, and how to add another.

- **Rule (REQ-012; owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** Chromium and
  the advisory data stay out of the default shell, so `nix develop` and `scripts/check.sh` never fetch them.

`scripts/check-default-shell.sh` checks the rule, for the released `ctxm` too, from the derivations alone: it builds
and fetches nothing.

## When they download
Nix fetches an input when an evaluated output reads it: entering its shell, `nix flake check`, or a plain
`nix flake update`. A shell is `default.overrideAttrs` plus what one script needs, entered with
`nix develop .#<name>`. Its first entry downloads, outside any script's time budget.

## The shells
- `audit`: `cargo-audit` for `Cargo.lock`, `osv-scanner` for `web/package-lock.json`, both offline.
  `CTXM_RUSTSEC_ADVISORIES` is the RustSec tree (`--db`), `CTXM_NPM_ADVISORIES` osv-scanner's database
  (`--local-db-path`); each has a `_DAY`, the day the lock records for its commit (the hash does not cover it).
  Entering needs the network again once a garbage collection removed the source.
- `browser`: `chromium` (a 1.9 GB closure) for the real-browser check, whose drivers still start the host's
  `google-chrome` (`../../web-ui/checks/browser-check.md`). `CTXM_CHROMIUM` is its path. Off `PATH`, nothing finds it
  by name; the host's `PATH` stays, so a driver starts `$CTXM_CHROMIUM` itself.

## The npm advisory database
`npmAdvisories` builds osv-scanner's database: every advisory under `advisories/` naming an npm package, zipped
unchanged as `osv-scanner/npm/all.zip` (12 MB). The build fails on a file that is not a plain-named regular file
holding one JSON object, on a selected file left unzipped, and on an empty selection. `jq` and `zip` only build it;
no shell has them (owner, same record: "Yes, jq and zip").

## Adding a shell
`browser` is the smallest example: one attribute beside `audit`.
- `ensure_devshell` (`scripts/lib/common.sh`) enters only `default` and returns at `CTXM_DEVSHELL=1`, which every
  shell sets: a script needing another shell enters it itself (nix rule 6). Name a tool by path when the host's
  must never be picked.
- A data input is `flake = false`, with a comment naming its reader, read only inside its shell. A new large
  package or input joins `scripts/check-default-shell.sh`.
- Must not change: `default`'s packages and variables, and `parts` (the product). The check prints the same
  derivations before and after.
