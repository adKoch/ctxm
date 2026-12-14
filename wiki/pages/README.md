---
covers: []
reviewed: 2026-12-14
---
# Wiki pages

The index of the wiki: every folder below has a `README.md` that lists each of its pages with what it answers, so every
page is reachable from here; how the wiki works is in `../guidelines.md`. A page says so where it describes unbuilt code
(the hosted server).

| Item | What it covers |
|---|---|
| `architecture/` | The hexagonal Rust workspace, ports and adapters, dependencies, error types, shared words, the flake, the glossary of terms and behaviours |
| `development/` | Rust workspace conventions, scripts, golden vector layout, packaging, web toolchain, writing wiki pages |
| `testing/` | Verification tiers, test layers, golden vectors, end-to-end tests, probes and helper tools |
| `core/` | The core crate: library model, format handlers, rendering, project history, plans |
| `cli/` | The `ctxm` command line: commands, library location, output, exit codes, plans and questions |
| `server/` | The axum local server: its API contract, request guard and local security |
| `web-ui/` | The Svelte + CodeMirror web UI: screens, look, security in the page, tests |
| `security/` | Review before code runs, path safety, uploads, credentials; trust boundaries, abuse tests, dependencies |
| `owner/` | Owner profile, product vision, documentation/UX taste, design rationale ("why X over Y") and rejected alternatives |

## Where to look first
| Question | Page |
|---|---|
| Which script, how long, where do logs go, what a budget stop does | `development/scripts/README.md`, `development/script-budgets/README.md`, `development/git-work/worktrees.md` |
| What does the flake pin, how is it updated | `architecture/toolchain/README.md`, `architecture/toolchain/updating.md` |
| Crates, features, error types, shared words | `architecture/dependencies.md`, `architecture/error-types.md`, `architecture/shared-words/README.md` |
| Which tests run where, tags, probes, tests of the scripts | `testing/tests-and-tags.md`, `testing/script-tests/README.md`, `testing/helper-tools/README.md`, `testing/tiers.md` |
| Domains and behaviours, every term | `architecture/glossary/behaviours/README.md`, `architecture/glossary/README.md` |
| A command, its output and exit codes | `cli/README.md`, `cli/output-and-exit-codes/README.md`, `cli/output-and-exit-codes/porcelain.md` |
| Plans, the question, a stale plan | `cli/apply-command/plans-and-questions.md` |
| Where the library and config live | `cli/library-commands/README.md` |
| Template versions, a release, the library status | `core/library/versions/README.md`, `cli/library-commands/template-release/README.md`, `cli/library-commands/library-status.md` |
| Format-2 target rendering, presets and template instances | `core/library/templates/target-rendering.md`, `core/library/templates/presets.md`, `core/history/instances.md`, `web-ui/screens/views/preview-presets.md` |
| A template's pin, two versions of one template, the clash warning | `core/history/version-pins/README.md`, `core/library/versions/two-versions/README.md`, `cli/output-and-exit-codes/clash-warning.md`, `server/plan-warnings/README.md` |
| The API contract and the guard | `server/api-contract.md`, `server/local-security/guard.md` |
| Trust boundaries, abuse tests, dependencies, the dependency audit | `security/README.md`, `security/audit/README.md` |
| The web UI: screens, look, security, tests | `web-ui/README.md` |
| Owner vision, taste, design rationale, rejected alternatives and owner profile | `owner/README.md`, `owner/profile.md`, `owner/vision-and-taste.md`, `owner/design-rationale.md` |
