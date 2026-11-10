---
covers: [scripts/**, docs/**, wiki/**]
reviewed: 2026-11-09
---
# Development

How to work on `ctxm`. Commands are in `docs/scripts.md` and `docs/setup.md`; the wiki links to them.

| Item | What it covers |
|---|---|
| `rust-workspace.md` | Workspace and code conventions as decided |
| `scripts.md` | Which script to run and when |
| `packaging/README.md` | The release binary from `nix build`, the source archive, `THIRD-PARTY-NOTICES` and its check, the files that carry the version |
| `packaging/install.md` | Installing `ctxm`: `scripts/install.sh`, `nix profile`, `nix run` |
| `packaging/versions.md` | The files that carry the program version; the API contract's own version |
| `packaging/gotchas.md` | What packaging ran into: refused shell words, a stub `nix` failure probe, stale notices, host tools, clean-system runs |
| `web-toolchain.md` | Node, npm packages through the flake, the web checks' tools, reviewing the lock |
| `web-gotchas.md` | What the web toolchain ran into: read-only store, Vite and Vitest traps, invisible characters |
| `golden-vectors/` | Layout of `tests/vectors/<format>/` (`README.md`) and the harness that runs it (`runner.md`) |
| `wiki-pages.md` | Writing and changing wiki pages |
| `working-in-worktrees.md` | Shell limits, temporary files, probe crates |
| `merge-and-check-recipes.md` | Checking a hand-merged `Cargo.lock`, replaying a merge, probing from a `git archive` copy |
