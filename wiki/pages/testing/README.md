---
covers: [tests/**, scripts/test.sh, scripts/check.sh]
reviewed: 2026-10-12
---
# Testing

| Item | What it covers |
|---|---|
| `tiers.md` | Minimal and full verification, who runs which |
| `golden-vectors.md` | What golden vectors are and when they are required |
| `e2e.md` | End-to-end tests of the CLI, server and web UI |
| `library-path-probes.md` | Path inputs to probe in library path checks |
| `probe-matrices.md` | Line-ending, unreadable-content and front-matter inputs to probe in handlers |
| `git-adapter-probes.md` | Revspec, tree, symlink and test-environment checks for the git adapter |

The rules are in `.claude/rules/verification.md`; the pages here summarize and point to it.
