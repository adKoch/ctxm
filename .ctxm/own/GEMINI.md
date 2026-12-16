## Project
- Goal: `ctxm`, a library of reusable, combinable files (Claude Code project files first, any text file in general)
  that are applied to projects with format-aware merging, a per-project history and 3-way updates. Local-first and
  offline; a CLI and a web UI; later a hosted server and subscriptions.
- Stack: Rust workspace (core, CLI, server), Svelte + CodeMirror web UI. Toolchain only via the Nix flake
  (`nix develop`); every step is a script in `scripts/` or documented in `docs/`.
- Commands (all work from the host or inside `nix develop`): build `scripts/build.sh` · unit tests `scripts/test.sh`
  · lint `scripts/lint.sh` · format `scripts/format.sh` · wiki check `scripts/check-wiki.sh` · the minimal check
  `scripts/check.sh` (`docs/scripts.md`). End-to-end tests of the CLI, server and web UI are the release-tester's.
- Layout: `crates/` Rust · `web/` Svelte UI · `tests/vectors/` golden merge cases · `docs/` commands and setup ·
  `scripts/` · `wiki/` the wiki (rules in `wiki/guidelines.md`, index `wiki/pages/README.md`) · `ctxm/` the agents'
  folder.
- Archive from before the templates (up to release 0.7): `records/` (requirements, ADRs, tasks, defects, changes,
  releases, by ITIL 5 practice) and `agents/` (the old roles' notes). Read them for history and decisions (cite
  `REQ-`, `ADR-` ids); add nothing. New requests, plans and releases go into `ctxm/`, numbered on from the archive
  (the next request is REQ-011, the next decision ADR-023).
- The remote is `origin` (github.com/adKoch/ctxm, private); push after each merge.
- Code rules for this project on top of the templates: `.claude/rules/ctxm-project.md`.
