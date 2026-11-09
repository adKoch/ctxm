---
covers: [crates/library-git/**, crates/core/src/library/**, tests/fixtures/library/**]
reviewed: 2026-11-09
---
# Library probes

What to probe when the library's paths or its git adapter change.

| Item | What it covers |
|---|---|
| `library-path-probes.md` | Path inputs to probe in library path checks |
| `git-adapter-probes.md` | Revspec, tree, symlink and test-environment checks for the git adapter |
| `git-writer-probes/` | Copy-in-place and description-save checks for the git adapter: refused copies, index races, bare repositories |
