---
covers: [scripts/update-advisories.sh, scripts/lib/advisories*.sh, scripts/audit/describe-data.mjs, scripts/audit/tests/refresh-run.mjs, scripts/audit/tests/refresh-tools.mjs, flake.lock]
reviewed: 2026-11-27
---
# The advisory refresh

How `scripts/update-advisories.sh` moves the advisory inputs, in which order, why it asks each upstream first, and what keeps its question to the upstream clean; the output and the steps to run it are in `docs/scripts.md` (The dependency audit).

- **Rule (owner, 2026-11-22, "No, direct only"; `ctxm/discussions/2026-11-20-migration-and-0-8.md`):** the refresh
  has no proxy support: its question to the upstreams connects to github.com directly, and no proxy setting of the
  caller reaches it.

`scripts/update-advisories.sh` runs in the default shell, so it works when the data pinned now can no longer be
fetched or built. Everything is based on a copy of `flake.lock` in a folder of the run under
`.cache/update-advisories/` (`--reference-lock-file`).

## The order
1. `prepare_work_dir`: the run's folder; then what would stop the refresh later is refused before anything is asked
   or downloaded: a `.cache/` on another file system than `flake.lock` (the last rename would not be one step), and a
   checkout path holding a `:` (the git ceiling could not be written); then the copy of the lock and the folders git
   and the tools run in.
2. `describe_pinned_data`: the date and counts of the data pinned now, only when it is in the store.
3. `read_upstream_heads`: each upstream's newest commit (`scripts/lib/advisories-upstream.sh`).
4. `write_new_lock`: `nix flake update` of the two inputs into the run's folder (`--option tarball-ttl 0`).
5. `require_upstream_heads`: the new lock pins exactly the commits asked in step 3.
6. `describe_new_data`: the audit shell built from the new lock, its date and counts (`describe-data.mjs`).
7. `require_controls_on_new_data`: the audit's controls (`require_controls_found`,
   `scripts/lib/advisories-scan.sh`) on the new data with the new shell's tools: data that lost a control's
   advisory is never installed, where before only the next audit refused it.
8. `replace_lock`: refuses when `flake.lock` no longer equals the copy, then renames the new lock over it.

A failure, or a stop, at any step leaves `flake.lock` byte for byte as it was. Tests:
`refresh-refusals.test.mjs`, `refresh-installs.test.mjs` (the controls start the new shell's tools),
`refresh-isolation.test.mjs`.

## Why it asks first
Nix answers from its cache when GitHub cannot be reached (a warning, exit 0). So step 3 asks each upstream with
`git ls-remote`, and step 5 refuses a new lock not pinning those answers; `--option tarball-ttl 0` stops Nix
reusing its last hour's answer.

## The question to the upstream
`ask_upstream_head` runs `git ls-remote` with an empty environment, an empty home, `GIT_CONFIG_NOSYSTEM=1`,
`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_TERMINAL_PROMPT=0`, `GIT_CEILING_DIRECTORIES` at the run's folder and a folder in
no repository, with `protocol.allow=never`, HTTPS allowed and `http.followRedirects=false`. So no configuration of the
checkout, the home, the system or the caller, and no proxy variable, reaches it. Certificates come from the store git
finds by itself; a certificate it cannot check is refused as that, not as a missing network. The stand-in `git` of
`scripts/audit/tests/standins/` reads configuration where git does, and answers with someone else's commit whenever
someone else would answer.

## Building the audit shell inside the budget
The refresh builds the audit shell from the new lock with a direct `nix develop` (`print_audit_shell_values`),
inside its own time budget: the one case where a shell is built inside a budget, since a named shell cannot be
entered from inside one (`../../development/script-budgets/extending.md`).
