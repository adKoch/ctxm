---
covers: [scripts/update-advisories.sh, scripts/lib/advisories.sh, scripts/audit/zip-count.mjs, scripts/audit/tests/refresh-run.mjs, flake.lock]
reviewed: 2026-11-22
---
# The advisory refresh

How `scripts/update-advisories.sh` moves the advisory inputs, why it asks each upstream first, and what keeps its
question to the upstream clean; the output and the steps to run it are in `docs/scripts.md` (The dependency audit).

`scripts/update-advisories.sh` runs in the default shell, so it works when the data pinned now can no longer be
fetched or built. It copies `flake.lock` into a folder of the run under `.cache/update-advisories/`
and bases everything on that copy (`--reference-lock-file`): the new lock (`--output-lock-file`), the audit shell built
from it (`print_flake_advisories`), the counts. Last, `replace_lock` refuses when `flake.lock` no longer equals the
copy, and renames the new lock from the run's folder over it (one file system, checked). `scripts/audit/zip-count.mjs`
counts the npm records from the archive's end record, or its zip64 end record past 65534: the default shell has no tool
that lists a zip. It does not run the audit's controls: the next audit does.

Nix answers from its cache when GitHub cannot be reached (a warning, exit 0). So `read_upstream_heads` first asks
each upstream for its newest commit (`ask_upstream_head`: `git ls-remote`, empty environment, outside any repository,
HTTPS only), and `require_upstream_heads` refuses a new lock not pinning those; `--option tarball-ttl 0` stops Nix
reusing its last hour's answer. Tests: `refresh-refusals.test.mjs`, `refresh-isolation.test.mjs`.

## The question to the upstream
`ask_upstream_head` runs `git ls-remote` with an empty environment, an empty home, `GIT_CONFIG_NOSYSTEM=1`,
`GIT_CONFIG_GLOBAL=/dev/null`, `GIT_TERMINAL_PROMPT=0`, `GIT_CEILING_DIRECTORIES` at the run's folder and a folder in
no repository, with `protocol.allow=never`, HTTPS allowed and `http.followRedirects=false`. So no configuration of the
checkout, the home or the caller, and no proxy variable, reaches it: the refresh needs a direct connection to
github.com. Certificates come from git's default store only. The stand-in `git` of `scripts/audit/tests/standins/`
reads configuration where git does.

## Building the audit shell inside the budget
The refresh builds the audit shell from the new lock with a direct `nix develop` (`print_flake_advisories`), inside its
own time budget: the one case where a shell is built inside a budget, since a named shell cannot be entered from
inside one (`../../development/script-budgets/extending.md`).
