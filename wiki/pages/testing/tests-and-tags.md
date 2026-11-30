---
covers: [crates/**/tests.rs, crates/core/tests/**, crates/server/tests/**, tests/**, web/tests/**, scripts/**/tests/**, scripts/test.sh, scripts/lib/script-tests.sh]
reviewed: 2026-11-29
---
# Tests, tags and failure history

The layers of tests, where each lives and when it runs; the project has no test tags and no failure history yet.

## Layers
| Layer | Place | Runs in |
|---|---|---|
| Unit | `mod tests;` in each Rust module, in `<module>/tests.rs` (`.claude/rules/ctxm-project.md` rule 3); shared doubles `MemoryProject`, `MemoryStore` (`tiers.md`) | `scripts/test.sh`, minimal tier |
| Golden vectors | `tests/vectors/<format>/<case>/`, harness `crates/core/tests/vectors/` (`../development/golden-vectors/README.md`) | `scripts/test.sh` |
| Contract | `crates/server/tests/contract/`: the server's replies against `docs/api/openapi.yaml` (`../server/server-tests.md`) | `scripts/test.sh` |
| Shared contract cases | `crates/core/tests/contract/`, no test target of its own: the same text is included by the core's and an adapter's unit-test module, so the cases run inside two unit-test binaries (`../core/library/versions/port/extending/contract-cases.md`) | `scripts/test.sh` |
| Web UI | `web/tests/*.test.ts` on Vitest with an emulated DOM (`../web-ui/checks/ui-testing.md`) | `scripts/test.sh` |
| Scripts | `scripts/<part>/tests/*.test.mjs` on `node --test`, each named in `scripts/lib/script-tests.sh`; bash scripts run in a scratch copy (`script-tests/README.md`) | `scripts/test.sh` |
| End to end | the `tests/e2e` member: `tests/e2e/tests/cli_*.rs`, `server_*.rs` and files per core area (`library_*`, `merge_*`, `copy_*`, `git_*`, `join_*`, `markdown*`, `toml.rs`); scripted journeys in `tests/e2e/release/` (`e2e/README.md`) | full tier, the tester |
| Browser | the flake's Chromium driven by `scripts/browser-check.sh` (drivers in `scripts/browser/drivers/`), at milestones (`../web-ui/checks/browser-drivers/README.md`); its guards' abuse cases, `scripts/browser/tests/*.test.mjs`, run first by it and in `scripts/test.sh` | the tester |

A test's domain is read from its path: the Rust module path for unit tests (`core::history::...`), the file prefix
for e2e (`cli_`, `server_`), the folder for vectors (the format).

## Tags
- No tagging command exists, and no test carries a `behaviour:`, `def:` or `rule:` tag. Every test runs; none is
  dormant. Tags, the four-question gate, the dormant cleanup and the listing of dormant tests
  are left out until a tagging command exists. A test may open with a `catches:` line already
  (`script-tests/README.md`).
- A test is found by the wiki page that names it, or by the file and path layout above.
- Benchmarks: none exist.

## Failure history
`scripts/check.sh` keeps one log per step in `.cache/check/`, overwritten at each run and local. Nothing records
failures by test, branch or domain, and no counts are committed.
