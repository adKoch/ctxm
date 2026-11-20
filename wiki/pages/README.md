---
covers: []
reviewed: 2026-11-20
---
# Wiki pages

The index of the wiki: every folder below has a `README.md` that lists each of its pages with what it answers, so every page is reachable from here; how the wiki works is in `../guidelines.md`. A page says so where it describes unbuilt code (the hosted server).

| Item | What it covers |
|---|---|
| `architecture/` | The hexagonal Rust workspace, ports and adapters, dependencies, error types, shared words, the flake |
| `development/` | Rust workspace conventions, scripts, golden vector layout, packaging, web toolchain, writing wiki pages |
| `testing/` | Verification tiers, test layers, golden vectors, end-to-end tests, probes and helper tools |
| `core/` | The core crate: library model, format handlers, rendering, project history, plans |
| `cli/` | The `ctxm` command line: commands, library location, output, exit codes, plans and questions |
| `server/` | The axum local server: its API contract, request guard and local security |
| `web-ui/` | The Svelte + CodeMirror web UI: screens, look, security in the page, tests |
| `security/` | Review before code runs, path safety, uploads, credentials; trust boundaries, abuse tests, dependencies |
| `glossary/` | Every term of the project: meaning, where defined, retired names |

## Where to look first
| Question | Page |
|---|---|
| Which script, how long, where do logs go | `development/scripts.md`, `development/git-work/worktrees.md` |
| What does the flake pin, how is it updated | `architecture/toolchain/README.md` |
| Crates, features, error types, shared words | `architecture/dependencies.md`, `architecture/error-types.md`, `architecture/shared-words.md` |
| Which tests run where, tags, probes | `testing/tests-and-tags.md`, `testing/helper-tools.md`, `testing/tiers.md` |
| Domains and behaviours | `glossary/behaviours.md` |
| A command, its output and exit codes | `cli/README.md`, `cli/output-and-exit-codes/README.md`, `cli/output-and-exit-codes/porcelain.md` |
| Plans, the question, a stale plan | `cli/apply-command/plans-and-questions.md` |
| Where the library and config live | `cli/library-commands/README.md` |
| The API contract and the guard | `server/api-contract.md`, `server/local-security/guard.md` |
| Trust boundaries, abuse tests, dependencies | `security/README.md` |
| The web UI: screens, look, security, tests | `web-ui/README.md` |
