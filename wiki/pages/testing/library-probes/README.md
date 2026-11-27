---
covers: [crates/library-git/**, crates/core/src/library/**, tests/fixtures/library/**]
reviewed: 2026-11-27
---
# Library probes

What to probe when the library's paths or its git adapter change.

| Item | What it covers |
|---|---|
| `library-path-probes.md` | Path inputs to probe in library path checks |
| `release-fixtures.md` | The e2e builders for releases, hostile tags, a release stored and a project locked by 0.7 |
| `git-adapter-probes.md` | Revspec, tree, symlink and test-environment checks for the git adapter |
| `version-read-probes.md` | Release listing from tags and opening a commit (`ReleaseStore`) |
| `git-writer-probes/` | Write checks for the git adapter: refused copies, index races, bare repositories, description saves, releases and their tags |
