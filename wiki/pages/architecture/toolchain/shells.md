---
covers: [flake.nix, flake.lock, scripts/lib/common.sh, scripts/check-default-shell.sh, scripts/check.sh]
reviewed: 2026-11-21
---
# Shells for large downloads

The `audit` and `browser` dev shells keep Chromium and the advisory data out of the default shell; this page says
what each holds, when it downloads, and how to add another.

- **Rule (REQ-012; owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** Chromium and
  the advisory data stay out of the default shell, so `nix develop` and `scripts/check.sh` never fetch them.

`scripts/check-default-shell.sh`, a step of `scripts/check.sh`, checks the rule without fetching anything
(`default-shell-check.md`).

## When they download
Nix fetches an input when an evaluated output reads it: entering its shell, `nix flake check`, or a plain
`nix flake update`. A shell is `default.overrideAttrs` plus what one script needs, entered with
`nix develop .#<name>`. Its first entry downloads, outside any script's time budget: a script enters its shell before
it takes its budget.

## The shells
- `audit`: `cargo-audit` for `Cargo.lock`, `osv-scanner` for `web/package-lock.json`, both offline.
  `CTXM_RUSTSEC_ADVISORIES` is the RustSec tree (`--db`), `CTXM_NPM_ADVISORIES` osv-scanner's database
  (`--local-db-path`); each has a `_DAY`, the day the lock records for its commit (the hash does not cover it).
  Entering needs the network again once a garbage collection removed the source.
- `browser`: `chromium` (a 1.9 GB closure) for the real-browser check, `scripts/browser-check.sh`
  (`../../web-ui/checks/browser-drivers/README.md`). `CTXM_CHROMIUM` is its path. Off `PATH`, nothing finds it
  by name; the host's `PATH` stays, so the check starts `$CTXM_CHROMIUM` itself and refuses a path outside the store.

## The npm advisory database
`npmAdvisories` builds osv-scanner's database: every advisory under `advisories/` naming an npm package, zipped
unchanged as `osv-scanner/npm/all.zip` (12 MB). The build fails on a file that is not a plain-named regular file, is
not JSON or does not hold exactly one object, on a selected file left unzipped, and on an empty selection, naming the
file or with jq's message; text from the source is printed only through the name allowlist. An npm advisory whose
fields moved is taken for another ecosystem's and left out without a sign. `jq` and `zip` only build it; no shell
has them (owner, same record: "Yes, jq and zip").

## Adding a shell
`browser` is the smallest example: one attribute beside `audit`, with `CTXM_SHELL` set to its name.
- `ensure_devshell` (`scripts/lib/common.sh`) returns at `CTXM_DEVSHELL=1`, which every shell sets. A script needing
  another shell starts with `ensure_named_shell <name> "$@"` instead (nix rule 6): it enters the shell unless
  `CTXM_SHELL` names it, never trusting a value the shell exports, and before the script's budget; inside another
  budget it refuses (`../../development/script-budgets/extending.md`). Name a tool by path when the host's must never
  be picked.
- A data input is `flake = false`, with a comment naming its reader, read only inside its shell; the check finds it
  in `flake.lock` by its `advisories-` name. A package of a shell joins the check's lists of names
  (`AUDIT_PACKAGES`, `BROWSER_PACKAGES`).
- Must not change: `default`'s packages and variables, and `parts` (the product). The check prints the same
  derivations before and after.
