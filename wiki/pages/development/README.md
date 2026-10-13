---
covers: [scripts/**, docs/**, wiki/**]
reviewed: 2026-10-13
---
# Development

How to work on `ctxm`. Commands are in `docs/scripts.md` and `docs/setup.md`; the wiki links to them.

| Item | What it covers |
|---|---|
| `rust-workspace.md` | Workspace and code conventions as decided |
| `scripts.md` | Which script to run and when |
| `packaging.md` | The release binary from `nix build`, the source archive, `THIRD-PARTY-NOTICES` and its check |
| `web-toolchain.md` | Node, npm packages through the flake, the web checks' tools and their gotchas |
| `golden-vectors.md` | Layout of `tests/vectors/<format>/` and the harness that runs it |
| `wiki-pages.md` | Writing and changing wiki pages |
| `working-in-worktrees.md` | Shell limits, temporary files, probe crates, checking a merged `Cargo.lock` |
