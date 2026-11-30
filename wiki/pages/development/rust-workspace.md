---
covers: [Cargo.toml, crates/**, rustfmt.toml, clippy.toml, .claude/rules/clean-code.md]
reviewed: 2026-11-22
---
# Rust workspace conventions

Only what the records decided; further conventions come from tasks.

## Structure
- A Cargo workspace; adapter placement is in `../architecture/workspace.md`. The members, as in the root
  `Cargo.toml`, are `crates/core` (package `ctxm-core`), `crates/cli` (package `ctxm-cli`, binary `ctxm`),
  `crates/library-git` (package `ctxm-library-git`, the git library adapter, TSK-012), `crates/project-fs`
  (package `ctxm-project-fs`, the project files adapter, TSK-028), `crates/server` (package
  `ctxm-server`, the local server, TSK-018) and `tests/e2e`.
- Version, edition and license are set once in `[workspace.package]`; shared dependency versions in
  `[workspace.dependencies]`, which crates reference with `.workspace = true`.
- `ctxm --version` prints the workspace version (clap `version` attribute).
- **Rule (ADR-002):** `core` knows no adapters.
- **Rule (`CLAUDE.md` Security):** a new dependency is proposed by the task that needs it and is always the owner's
  decision (network-security rule 12; nix rule 3 for tools). ADR-012's "the reviewer decides" is superseded by
  `CLAUDE.md` (owner, 2026-11-22); see `../architecture/dependencies.md`.

## Code style
Clean code rules apply to product and test code alike: `.claude/rules/clean-code.md`. Read it before writing; this page
does not copy it. Only test functions may reach 30 lines (rule 11); a named test builder or helper, such as an e2e
journey setup, is a normal function of 20 (TSK-124 review). Format with `scripts/format.sh` (`rustfmt.toml`: edition
2021, `max_width` 100); lint (clippy with warnings as errors) with `scripts/lint.sh`. Clippy counts `self` as an
argument, so `clippy.toml` sets the limit to 4: methods with `self` and 3 arguments pass (rule 4). The lint therefore
does not catch a free function with 4 arguments; review does (threshold 3 would reject compliant methods). Doc comments
sit above the attributes they describe: a test's `./` goes before its `#[test]`, as in the rest of the codebase
(TSK-052). Merging parallel tasks that both touch `Cargo.lock`: `git-work/worktrees.md`.

## Branches and tasks
- **Rule (`CLAUDE.md` "Branches and merging"):** each item works on a branch named after its task, cut from `main`, in
  its own worktree; commits say `<task-name>: <what changed>`. ADR-001's `task/TSK-nnn-<slug>` naming is superseded
  by `CLAUDE.md` (owner, 2026-11-22). Releases have no branches until there is a usable one.
- **Rule (ADR-001):** every merge and format handler change comes with golden vectors; see `golden-vectors/README.md`.

## Adding a variant, field or kind
The compiler finds the exhaustive `match`es; it does not find the places that match on a word. After adding an error
variant, a porcelain kind, a record field or an API word, `grep -rn "<name>" crates tests docs web` and compare with a
finished case: porcelain kinds also go in `docs/cli.md` (`../cli/output-and-exit-codes/porcelain.md`), API words in
`crates/server/src/api/refusal.rs`, `docs/api/` and `web/stub/`, a web screen kind in
`../web-ui/screens/addresses/README.md`. Put each such file in the task's `scope:`.

## Upgrading a locked crate
`cargo update -p <crate> --precise <version>`, then `cargo fetch --locked`, then `scripts/notices.sh`: notices.sh runs
`cargo metadata --frozen` and fails with "failed to download" until the new crate is fetched. Raise the manifest's floor
with it when an advisory asks for one (`../security/dependencies.md`). No script does these steps yet; `docs/web-ui.md`
holds the npm side.

## Reproducibility
- **Rule (REQ-001, P6):** every step works through `nix develop` plus a script or doc. Setup: `docs/setup.md`.

See the scripts pages of this folder (`scripts/README.md`, not the repository's `scripts/`) and `../testing/README.md`.
