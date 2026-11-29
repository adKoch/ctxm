---
covers: [flake.nix, flake.lock, nix/named-shells.nix, nix/advisories.nix, nix/default-shell.nix, scripts/lib/common.sh, scripts/check-default-shell.sh, scripts/check.sh]
reviewed: 2026-11-27
---
# Shells for large downloads

The `audit` and `browser` dev shells keep Chromium and the advisory data out of the default shell; this page says
what each holds, when it downloads, and where a new tool, shell or input goes.

- **Rule (REQ-012; owner, 2026-11-20, D1 in `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** Chromium and
  the advisory data stay out of the default shell, so `nix develop` and `scripts/check.sh` never fetch them.

`scripts/check-default-shell.sh`, a step of `scripts/check.sh`, checks the rule without fetching anything
(`default-shell-check.md`).

## When they download
Nix fetches an input when an evaluated output reads it: entering its shell, `nix flake check`, or a plain
`nix flake update`. A shell is `default.overrideAttrs` plus what one script needs (`nix/named-shells.nix`), entered
with `nix develop .#<name>`. Its first entry downloads, outside any script's time budget: a script enters its shell
before it takes its budget.

## The shells
- `audit`: `cargo-audit` for `Cargo.lock`, `osv-scanner` for `web/package-lock.json`, both offline; the npm data is
  built by `npmAdvisories` (`npm-advisories.md`). Four variables, each by path or tree, off `PATH`: `CTXM_CARGO_AUDIT`
  and `CTXM_OSV_SCANNER` name the tools, `CTXM_RUSTSEC_ADVISORIES` is the RustSec tree (`--db`), `CTXM_NPM_ADVISORIES`
  osv-scanner's database (`--local-db-path`); the audit and the refresh start each tool by its variable, never by name,
  and the audit refuses a shell whose four are not this flake's. No day is kept: the audit reads the data's dates from
  the data (`../../security/audit/README.md`). Entering needs the network again once a garbage collection removed the
  source.
- `browser`: `chromium` (a 1.9 GB closure) for the real-browser check, `scripts/browser-check.sh`
  (`../../web-ui/checks/browser-drivers/README.md`). `CTXM_CHROMIUM` is Chromium's path, off `PATH`; the check starts
  it by that path and refuses any other. `CTXM_SETPRIV` (from the default shell, off `PATH`) names `setpriv`, which
  the check starts the browser and its servers by, so the kernel ends them with the check
  (`../../web-ui/checks/browser-drivers/pipe-and-children.md`).

## Adding a tool, a shell or an input
`adding-to-the-flake.md`.
