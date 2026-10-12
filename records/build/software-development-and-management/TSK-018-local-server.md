---
id: TSK-018
title: "`ctxm serve`: the local server implementing the API contract"
status: working
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-018-local-server
depends_on: [TSK-017, TSK-046, TSK-019]
scope: [crates/server/** (new), Cargo.toml, Cargo.lock, crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `serve` lines only), crates/cli/src/commands/serve.rs (new), crates/cli/Cargo.toml (dependency lines), tests/e2e/src/** (fixtures), tests/e2e/tests/server*.rs (new), docs/api/** (the text that still says the core lacks what TSK-046 added), docs/cli.md, docs/web-ui.md (the server side only), scripts/build.sh (build order only), flake.nix (only if embedding the UI needs it), wiki/pages/server/**, wiki/pages/cli/**]
wiki:
  - wiki/pages/core/history/resolve.md   # plan_resolve and the content variant: refusals, id, risks, the write plan the server sends
  - wiki/pages/core/history/status-and-diff.md   # status and diff lines the server must report as the CLI does
  - wiki/pages/core/history/registry.md   # every_project: the registered projects the server lists
  - wiki/pages/core/library/joining.md   # compose_link and compose_copy refusals behind composeTemplate
  - wiki/pages/core/library/writing-copies.md   # LibraryWriter::store_copy: how a composed template is committed
  - wiki/pages/core/history/plans/update-plan.md   # getIncoming: the update plan and its identifier, shown read-only
  - wiki/pages/architecture/ports-and-adapters.md   # the server is an adapter; GitLibrary and ProjectDir
  - wiki/pages/architecture/project-fs-adapter.md   # ProjectDir refusals the server inherits
  - wiki/pages/cli/output-and-exit-codes.md   # the `cli` exit-code field and the CLI output to compare with
  - wiki/pages/cli/porcelain.md   # the fixed words the responses must carry
  - wiki/pages/cli/library-and-config.md   # how the CLI finds the library and home; `serve` reuses it
  - wiki/pages/development/web-toolchain.md   # the UI build the binary embeds; build order, CTXM_WEB_* variables
  - wiki/pages/web-ui/structure.md   # the contract stub and the built files the server serves
  - wiki/pages/security/README.md   # code-running marks and the secrets rules behind the denylist
  - wiki/pages/testing/probes/cli-binary-probes.md   # reviewer: probing the built binary
  - wiki/pages/development/rust-workspace.md   # new crate: workspace layout and dependency rules
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-046 worker (openapi-core-gaps-text)]
approved_by: adam koc (release plan 0.1, milestone 4; ADR-002, ADR-008, ADR-009)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/api-contract.md   # the operations, the core function behind each, the text rule, what stays CLI-only
- wiki/pages/server/local-security.md   # every refusal the server must make and what it may write
- wiki/pages/web-ui/README.md   # what the UI sends and expects: token, nonce placeholder, CSP, withheld content

[worker]
- wiki/pages/development/scripts.md   # build order (UI before the Rust crates) and the minimal tier

[reviewer]
- wiki/pages/testing/probing-refusals.md   # one construct per hostile-request case

[tester]
- wiki/pages/testing/e2e.md   # how end-to-end tests start the binary on a temporary home and library

## Goal
`ctxm serve` starts the local server on this machine: it answers every operation of the API contract
(docs/api/openapi.yaml) from the local library and the registered projects through the same core functions as the
CLI, and serves the web UI built by TSK-019 from the one `ctxm` binary, under the contract's security rules
(REQ-001 §4.8, ADR-002, ADR-008, ADR-009).

## Acceptance criteria
```gherkin
Scenario: the server answers the contract
  Given a temporary library with templates and two registered projects, one with a conflicted file
  When `ctxm serve` runs and each operation of the contract is called with the printed token
  Then each response matches the contract's schema and status codes, and what it reports (templates, preview, status,
    diffs, incoming plan identifier) is what the CLI reports for the same library and project

Scenario: a resolution from the web UI is what the CLI then sees
  Given a conflicted file
  When the resolution is planned with content and then sent with its plan identifier
  Then the file holds the content, `ctxm status` lists it as no longer conflicted, and a resolution whose plan changed
    in between (file, lock or content) is refused with nothing written

Scenario: requests from elsewhere are refused
  Given the running server
  When a request comes without the token, with a wrong token, with a foreign Host or Origin, as a CORS preflight, with
    a non-JSON or oversized body, or for an unregistered project or a denylisted path
  Then it is refused as the contract says and nothing is read from or written to any project

Scenario: the web UI is served safely
  Given the built UI
  When `/` and its assets are requested
  Then the page comes with the contract's headers (CSP with a fresh nonce per response put into the page, no
    framing), assets come from the binary itself, and the server listens on 127.0.0.1 only and prints the tokened
    address without opening a browser

Scenario: the contract's text matches the core
  Given TSK-046's core functions
  When docs/api is read
  Then every core function it names exists, and no text says the core lacks `every_project`, `compose_link` or the
    resolution with content
```

## Constraints
- The server is an adapter (ADR-002): no content logic of its own; reads and writes go through the core and the
  existing adapters (`crates/library-git`, `crates/project-fs`). It writes only what the contract allows (a compose,
  a reviewed resolution).
- One binary (ADR-009): the built UI is part of `ctxm`; the build order makes the UI before the Rust crates.
- New dependencies (an HTTP stack such as axum and its runtime) per ADR-012; the reviewer decides, impactful ones go
  to the owner.
- CodeMirror sets some `style` attributes that the contract's CSP blocks (TSK-019 review): the CSP stays as the
  contract says; the Submission says what this changes on the page.

## Out of scope
- The web UI's project screens (TSK-020); apply, update, unapply and update --all over HTTP (CLI-only in 0.1).

## Testing notes
End-to-end tests start `ctxm serve` on a temporary home, library and projects and call it over HTTP; hostile
requests one construct per case; check nothing is written on refusals; compare with the CLI's output.

## Release notes
`ctxm serve` runs a local web UI to browse, preview and compose templates (projects follow).

## Log
- 2026-10-12: created by the Leader (outline). Milestone 4, wave 2, in parallel with TSK-019.
- 2026-10-12: re-cut: the core additions move to TSK-046 (wave 2, with TSK-019); TSK-018 follows in wave 3 and serves
  TSK-019's built files.
- 2026-10-12: written in full by the Leader after TSK-017, TSK-046 and TSK-019 merged; folds in proposed
  `openapi-core-gaps-text` (TSK-046 worker). Milestone 4, wave 3.
- 2026-10-12: librarian batch 86a5780 set `wiki:` and Must read (flag: about 5 areas). Leader: kept as one task — one adapter crate plus the embedding, the core needs no change; dispatched to worker (worktree), milestone 4 wave 3.
