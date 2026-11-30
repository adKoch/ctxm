---
covers: [scripts/**, docs/**, wiki/**]
reviewed: 2026-11-30
---
# Development

How to work on `ctxm`. Commands are in `docs/scripts.md` and `docs/setup.md`; the wiki links to them.

| Item | What it covers |
|---|---|
| `rust-workspace.md` | Workspace and code conventions as decided |
| `scripts/` | The scripts in general (`README.md`); which script to run and when (`when-to-run.md`); the shared helpers, exit codes and budgets in short (`helpers.md`); one test at a time and adding a form (`focused-tests.md`); the refusals a form keeps (`form-refusals.md`); the probe scripts (`probe-tools.md`) |
| `script-budgets/` | The time budget of every script: overview and reading the code (`README.md`); how a stop works (`how-it-works.md`); the watch in the run (`watch.md`); how a new script gets its budget (`extending.md`); what a change must keep (`must-not-change.md`); its saved tests (`tests.md`); what it does not cover (`limits.md`); the stop in detail and what no test holds (`stop-details.md`) |
| `packaging/README.md` | The release binary from `nix build`, the source archive, `THIRD-PARTY-NOTICES` and its check, the files that carry the version |
| `packaging/install.md` | Installing `ctxm`: `scripts/install.sh`, `nix profile`, `nix run` |
| `packaging/versions.md` | The files that carry the program version; the API contract's own version |
| `packaging/gotchas.md` | What packaging ran into: shell words an agent's shell may refuse, a stub `nix` failure probe, stale notices, host tools, clean-system runs |
| `web/` | The web toolchain: Node, npm packages through the flake, the web checks' tools, reviewing the lock (`README.md`); lint and format of `scripts/` itself (`script-checks.md`); what it ran into (`gotchas.md`) |
| `golden-vectors/` | Layout of `tests/vectors/<format>/` (`README.md`) and the harness that runs it (`runner.md`) |
| `wiki-pages.md` | Writing and changing wiki pages |
| `wiki-checks.md` | The finders of `scripts/check-wiki.sh` (line width, `covers:` paths, pages the code names); adding a check; what must not change |
| `git-work/` | Working in worktrees: shell limits, temporary files, probe crates (`worktrees.md`); recipes for checking a merge (`recipes.md`); escapes, timeouts and job control in an agent's shell (`agent-shell.md`) |
