---
covers: [tests/**, scripts/test.sh, scripts/check.sh, wiki/pages/testing/**]
reviewed: 2026-11-27
---
# Testing

How the project is verified: the tiers, golden vectors, end-to-end tests and the probes reviewers and testers use.

| Item | What it covers |
|---|---|
| `tiers.md` | Minimal and full verification, who runs which |
| `tests-and-tags.md` | The test layers and their places; tags and failure history (none yet) |
| `script-tests/` | Tests of the scripts: where they live and how a test is named (`README.md`); how a test of a bash script is added, `node --test` arguments (`adding.md`) |
| `helper-tools/` | The helper tools (sandboxes, stub, drivers, probe scripts, the code point writer); writing a probe; from probe to test |
| `golden-vectors.md` | What golden vectors are and when they are required |
| `e2e/` | End-to-end tests of the CLI, server and web UI |
| `method/` | How to probe: inputs to try in handlers (`probe-matrices.md`), probing a refused construct (`probing-refusals.md`) |
| `library-probes/` | Path checks of the library and the git adapter: revspec, tree, symlinks, copy-in-place, description saves, release tags and release fixtures |
| `probes/` | Probe topics from milestones 3 and 4: CLI binary, BOM, history lock and apply plan, mutations, section merges, unapply, the server |

The rules this wiki works from: `.claude/rules/clean-code.md` (tests, workflow) and the project rules in
`.claude/rules/`; the pages here summarize and point to them.
