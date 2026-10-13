---
id: TSK-018
title: "`ctxm serve`: the local server implementing the API contract"
status: completed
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
rounds: { review: 2/3, defect: 0/3 }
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
- 2026-10-12: submission c4bdbe9 on task/TSK-018-local-server (crates/server with axum + tokio; UI embedded by
  build.rs from web/dist; contract tests in crates/server/tests/contract validate replies against openapi.yaml;
  `ctxm serve [--port N]`, default 7400). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — each operation calls the core function the contract names, and classifying fields are the porcelain's fixed words (hence api/words.rs mirroring porcelain/words.rs)
  Wiki: must-read wiki/pages/server/local-security.md — Host/Origin 403 on every request including UI files, OPTIONS 403, no Access-Control-* header ever, 415 non-JSON / 413 over 16 MiB, denylisted content withheld but listed
  Wiki: must-read wiki/pages/web-ui/README.md — the built page holds `__CTXM_CSP_NONCE__` in `<meta name="ctxm-csp-nonce">` for the server to replace per response; the token arrives as `Authorization: Bearer`
  Wiki: must-read wiki/pages/development/scripts.md — web steps build before the Rust build so web/dist exists when crates/server/build.rs embeds it; minimal tier is scripts/check.sh
  Wiki: also used wiki/pages/core/history/resolve.md, wiki/pages/core/library/joining.md, wiki/pages/core/history/registry.md, wiki/pages/cli/library-and-config.md, wiki/pages/testing/e2e.md, wiki/pages/development/web-toolchain.md, wiki/pages/architecture/workspace.md (axum named by ADR-002, ADR-012 dependency rules)
  Wiki: created wiki/pages/server/local-server.md (crate layout, what it takes from the CLI, conventions, tests, gotchas)
  Wiki: updated wiki/pages/server/api-contract.md (stale bullet removed, contract tests), wiki/pages/server/local-security.md (as built: check order, headers, token/nonce sizes, tests), wiki/pages/server/README.md, wiki/pages/cli/README.md (serve)
  Wiki: missing wiki/pages/development/rust-workspace.md (member list lacks crates/server), wiki/pages/architecture/workspace.md (accepted crates: the axum stack, base64, getrandom, serde_json, dev serde_norway), wiki/pages/testing/e2e.md (server fixtures and crates/server/tests/contract) — outside my scope, for the librarian
  Wiki: saved ~15 min (wiki/pages/server/local-security.md, the full refusal list in one place) | cost ~5 min (how the CLI registers project paths, to make getIncoming's plan id match: found in update_all_sandbox `Machine::project` and registry/registration.rs)
  Dependency: axum 0.8 (default-features off; http1, json, query, tokio) + tokio 1 (rt, net; current-thread runtime) — the HTTP server ADR-002 names — alternatives considered: tiny_http (fewer crates but synchronous, no typed extractors, and not the stack ADR-002 decided) — about 32 new runtime crates (hyper, hyper-util, http, http-body(-util), tower(-layer/-service), mio, socket2, bytes, futures-core/-task/-util, matchit, mime, serde_path_to_error, serde_urlencoded, tokio-macros, slab, atomic-waker, httparse, httpdate, itoa, pin-project-lite, sync_wrapper, zmij), all MIT or MIT/Apache-2.0, pure Rust, no native build; over ADR-012's ~30-crate line, so likely an owner decision even though ADR-002 already names axum; binary size not measured
  Dependency: serde_json 1 — JSON bodies; axum's json feature pulls it in anyway — alternatives: none sensible — included in the count above, MIT/Apache-2.0
  Dependency: base64 0.22 — `Content` with `encoding: base64` (contract) for bytes that are not UTF-8 — alternative: a hand-written codec (~40 lines) — no dependencies, MIT/Apache-2.0
  Dependency: getrandom 0.4 — the 256-bit start token and the per-response CSP nonce from the OS — alternatives: rand (larger) — already in Cargo.lock through tempfile, so no new crate; MIT/Apache-2.0
  Dependency: serde_norway 0.9 (dev-only, crates/server) — reads docs/api/openapi.yaml so the contract tests validate replies against the real schemas — alternatives: serde_yaml (archived), yaml-rust2/saphyr (pure Rust but larger trees) — adds unsafe-libyaml-norway and ryu, MIT/Apache-2.0, tests only, not in the binary
  Proposed: records/build/software-development-and-management/proposed/adapter-helpers-shared.md
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: the CORS-preflight test carries two refused constructs, so
  "OPTIONS is 403" is untested; non-blocking: no test of a refused write without the token or with a foreign Origin,
  nor of a chunked oversized body; `serve --porcelain` address not a record; a `.git` template name gives 500 →
  proposed; code repeated from the CLI → proposed; resolution.rs at 201 lines). 70 hostile probes matched the
  contract with nothing written. Reviewer's lines:
  Dependency: axum 0.8 + tokio 1 (with hyper, tower, http, mio, socket2 and the rest of the stack) — owner — ADR-002 already names axum, and no realistic alternative fits it (tiny_http is synchronous and not the decided stack). All crates are MIT or Apache-2.0, pure Rust, no native build, well maintained. But Cargo.lock grows from 86 to 123 packages: about 33 new runtime crates, past ADR-012's ~30-crate line. The measured release binary goes from 6.37 MB (main) to 8.60 MB (+2.23 MB, +35%). Of that, 0.27 MB is the embedded UI and about 1.96 MB is the server stack and code. Both are ADR-012 decision 3 criteria. My recommendation to the owner: accept.
  Dependency: serde_json 1 — accepted — axum's json feature brings it in anyway. Standard, MIT/Apache-2.0, no new transitive surprises (zmij is its float formatter).
  Dependency: base64 0.22 — accepted — the contract's `encoding: base64`. No dependencies, MIT/Apache-2.0, widely used; hand-writing a codec would be our own untested code.
  Dependency: getrandom 0.4 — accepted — the token and nonce from the OS. It was already in the lock through tempfile (`cargo tree -i` confirms), so no new crate; MIT/Apache-2.0.
  Dependency: serde_norway 0.9 (dev-only) — accepted — reads openapi.yaml so the contract tests check replies against the real schemas. It adds unsafe-libyaml-norway and ryu to tests only, nothing to the binary. serde_yaml is archived, so this maintained fork is the reasonable choice.
  Wiki: must-read wiki/pages/testing/probing-refusals.md — one construct per case, and the refusal must be shown to be the one meant (it found finding 1)
  Wiki: also used wiki/pages/server/local-security.md (the refusal list I probed and the check order), wiki/pages/server/api-contract.md, wiki/pages/web-ui/README.md (nonce meta, withheld content), wiki/pages/core/history/resolve.md (plan_resolve without content writes only the lock, so a denylisted path without content leaks no lines), .claude/rules/clean-code.md, records/design/architecture-management/ADR-012 (decision 3 criteria)
  Wiki: missing — how to probe the server by hand (setup without the e2e crate, curl flags, stopping it by PID). I saved it in agents/reviewer/server-http-probes.md for the librarian.
  Wiki: saved ~15 min (wiki/pages/server/local-security.md: the refusal list and check order in one place) | cost ~5 min (how to start the server on a temporary home and registry by hand; testing/probes/cli-binary-probes.md does not cover serve)
  Proposed: records/build/software-development-and-management/proposed/template-name-git-segment.md
- 2026-10-12: back to the worker, review round 2/3; the axum/tokio dependency goes to the owner before merging.
- 2026-10-12: owner decision on the axum/tokio stack (ADR-012 decision 3): "Accept (Recommended)".
- 2026-10-12: round 2 submission be51ddd (OPTIONS refusal tested alone; refused writes without token, foreign Host or
  foreign Origin leave the project unchanged; resolution.rs 196 lines). Worker's lines:
  Wiki: must-read wiki/pages/server/api-contract.md — each operation calls the core function the contract names; the replies carry the porcelain's fixed words
  Wiki: must-read wiki/pages/server/local-security.md — OPTIONS is 403 and no Access-Control-* header is ever sent; Host and Origin must name the server itself
  Wiki: must-read wiki/pages/web-ui/README.md — the UI sends `Authorization: Bearer` on every API request, so a resolution request without it is a hostile one
  Wiki: must-read wiki/pages/development/scripts.md — the minimal tier is scripts/check.sh, with the UI built before the Rust crates
  Wiki: also used wiki/pages/testing/probing-refusals.md — one construct per case (the rule the finding cited)
  Wiki: updated wiki/pages/server/local-security.md (the new test file, and why a test of one rule sends only that construct: the guard's check order lets a foreign Origin hide the OPTIONS rule)
  Wiki: saved ~5 min (wiki/pages/testing/probing-refusals.md) | cost ~0 min
  Proposed: records/build/software-development-and-management/proposed/adapter-helpers-shared.md
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-13: review round 2: PASS (round-1 findings 1 and 6 fixed, 2 mostly done; 3–5 stay non-blocking: porcelain
  outside scope, two proposed items). Reviewer's lines:
  Dependency: axum 0.8 + tokio 1 — owner — decided by the owner, verbatim as relayed by the Leader: "Accept (Recommended)"; the stack is unchanged since round 1.
  Dependency: serde_json 1, base64 0.22, getrandom 0.4, serde_norway 0.9 (dev) — accepted in round 1; unchanged.
  Wiki: must-read wiki/pages/testing/probing-refusals.md — one construct per case; the fixed preflight test now isolates OPTIONS and checks its own message
  Wiki: read wiki/pages/server/local-security.md (the guard's check order; the worker's edit to it)
  Wiki: saved ~5 min (wiki/pages/server/local-security.md, check order) | cost ~0 min
  Proposed: records/build/software-development-and-management/proposed/template-name-git-segment.md (filed in round 1, unchanged)
- 2026-10-13: merged into main (9128b64); scripts/check.sh ok.
