---
covers: [tests/**, scripts/test.sh, scripts/check.sh, wiki/pages/testing/probes/**]
reviewed: 2026-10-12
---
# Testing

How the project is verified: the tiers, golden vectors, end-to-end tests and the probes reviewers and testers use.

| Item | What it covers |
|---|---|
| `tiers.md` | Minimal and full verification, who runs which |
| `golden-vectors.md` | What golden vectors are and when they are required |
| `e2e.md` | End-to-end tests of the CLI, server and web UI |
| `library-path-probes.md` | Path inputs to probe in library path checks |
| `probe-matrices.md` | Line-ending, unreadable-content and front-matter inputs to probe in handlers |
| `probing-refusals.md` | How to probe a refused construct: one per case, named error, registered globals |
| `git-adapter-probes.md` | Revspec, tree, symlink and test-environment checks for the git adapter |
| `git-writer-probes/` | Copy-in-place and description-save checks for the git adapter: refused copies, index races, bare repositories |
| `probes/` | Probe topics from milestones 3 and 4: CLI binary, BOM, history lock and apply plan, mutations, section merges, unapply, the server |

The rules are in `.claude/rules/verification.md`; the pages here summarize and point to it.
