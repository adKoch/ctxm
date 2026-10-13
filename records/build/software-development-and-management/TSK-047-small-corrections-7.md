---
id: TSK-047
title: Small corrections — one home for the shared review helpers, `.git` names refused, `serve --porcelain` record
status: completed
requirement: REQ-001
release: 0.1
milestone: 4
branch: task/TSK-047-small-corrections-7
depends_on: [TSK-018]
scope: [crates/core/src/** (shared helpers and the name check only), wiki/pages/core/history/**, wiki/pages/core/rendering/**, crates/cli/src/**, crates/server/src/**, crates/server/tests/**, crates/*/Cargo.toml (path dependencies only), tests/e2e/src/** (fixtures only), tests/e2e/tests/cli_serve*.rs, tests/e2e/tests/server*.rs, docs/cli.md, wiki/pages/server/**, wiki/pages/cli/**, wiki/pages/core/library/**]
wiki:
  - wiki/pages/cli/output-and-exit-codes.md   # `--porcelain` and escaping, for the serve record
  - wiki/pages/core/library/writing-copies.md   # how the git library stores a copy and what it refuses (the `.git` path)
  - wiki/pages/core/library/template-toml.md   # template names and path checks
  - wiki/pages/core/history/plans/update-plan.md   # the "up to date" test of an update
  - wiki/pages/core/history/plans/apply-plan.md   # the project built-ins and the apply review
  - wiki/pages/core/history/status-and-diff.md   # a change's diff with an absent side
  - wiki/pages/server/api-contract.md   # `invalid-name` and the words both adapters must give
  - wiki/pages/architecture/ports-and-adapters.md   # the core stays free of adapter concerns
  - wiki/pages/testing/library-path-probes.md   # name and path shapes to probe (`.git` segments)
  - wiki/pages/testing/probes/server-probes.md   # probing compose and `serve --porcelain` by hand
  - wiki/pages/testing/probes/cli-binary-probes.md   # running the binary in isolation
  - wiki/pages/testing/e2e.md   # Served and the CLI sandbox fixtures
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-018 worker, TSK-018 reviewer]
approved_by: adam koc (standing approval for corrections)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/server/local-server.md   # closest model: names the twin helpers to merge; its contract tests must stay unchanged
- wiki/pages/cli/porcelain.md   # the record shape (fixed fields, escaping) and `porcelain/words.rs`

[worker, reviewer]
- wiki/pages/core/library/joining.md   # `compose_copy`/`compose_link` and the name checks the `.git` refusal belongs to

## Goal
Three corrections from TSK-018. First, the CLI and the local server each hold the same pure review helpers, each copy
naming its twin, so the web UI and the CLI could disagree (REQ-001 §6; `docs/api/README.md`: "the UI and the CLI
cannot disagree"). Second, a template name with a `.git` segment gets `500 write-failed` from the git adapter, where
the contract gives `400 invalid-name`. Third, `ctxm serve --porcelain` prints its address as a plain line instead of
a porcelain record.

Proposed items folded in: `adapter-helpers-shared` (TSK-018 worker) and `template-name-git-segment` (TSK-018
reviewer). The third correction is TSK-018 review round 1, finding 3.

The helpers repeated in both adapters:
- the fixed words of change kinds, code marks and warnings: `crates/cli/src/porcelain/words.rs` and
  `crates/server/src/api/words.rs`;
- a change's diff with `/dev/null` for an absent side: `crates/cli/src/commands/apply/question.rs` `file_diff` and
  `crates/server/src/api/sides.rs`;
- the project built-ins `project.name` and `project.path`, and the "update is up to date" test:
  `commands/apply.rs`, `commands/update/planner.rs` and `crates/server/src/api/incoming.rs`.

Found by probing `composeTemplate` with `{"name":".git","join":"copy","sources":["rust"]}` at TSK-018 c4bdbe9 (nothing
was written). The refusal read: "the library could not be written: invalid path:
'local/templates/.git/template.toml'".

## Acceptance criteria
```gherkin
Scenario: one source for the review's words and diffs
  Given the CLI and the local server
  When either names a change kind, a code mark or a warning, diffs a planned change, or decides an update is up to date
  Then both use the same code for it, and the CLI's porcelain, diff lines and the API's replies are unchanged byte for
    byte

Scenario: a name the library cannot store is an invalid name
  Given a library with a template `rust`
  When a template is composed by copy or link with the name `.git` (or a segment `.git` inside it), through the core
    or the API
  Then it is refused as an invalid name naming `.git` (`400 invalid-name` over the API), and the library has no new
    commit

Scenario: serve's address in porcelain
  Given `ctxm serve --porcelain`
  When the server starts
  Then its address with the token is printed as one porcelain record with fixed fields, escaped as every record is,
    and without `--porcelain` the output is unchanged
```

## Constraints
- Behaviour unchanged apart from the three outcomes above; the contract (docs/api/openapi.yaml) is not changed.
- The core stays free of adapter concerns (ADR-002); existing porcelain record kinds keep their fields.
- Dependencies per ADR-012 (none expected).

## Out of scope
- Other reserved names (`reserved-paths-research.md`); the web UI (TSK-020, in parallel).

## Testing notes
The existing CLI end-to-end tests and the server's contract tests pass unchanged. Compose `.git` over the API and
through the core, and compare the library's commit before and after. Start `ctxm serve --porcelain` on a temporary
home and read its first line.

## Release notes
`ctxm serve --porcelain` prints its address as a record; a `.git` template name is refused clearly.

## Log
- 2026-10-13: created by the Leader from triage after TSK-018 merged. Folds in proposed `adapter-helpers-shared` and
  `template-name-git-segment`, plus TSK-018 review finding 3. Milestone 4, wave 4, in parallel with TSK-020 (no code
  overlap: TSK-020 is `web/**`).
- 2026-10-13: librarian batch 81b4d01 set `wiki:` and Must read (no flags). Dispatched to worker (worktree), milestone 4 wave 4.
- 2026-10-13: submission 5534950 on task/TSK-047-small-corrections-7 (shared words as `name()` on core enums in
  `crates/core/src/words.rs`; `status::ChangeSides::diff`; `ProjectBuiltins::of_folder`; `UpdatePlan::is_up_to_date`;
  `PathProblem::GitFolder` refused case-insensitively in the compose name check; porcelain kind `serving` with address,
  port, token, printed after the `library` record). Leader: "read its first line" in the testing notes means the
  first line after the `library` record every library command prints first; the field set goes to the reviewer.
  Proposed items were already removed from `proposed/` by the Leader. Worker's lines:
  Wiki: must-read wiki/pages/server/local-server.md — it named the twin helpers (porcelain/words.rs, apply/question.rs, apply.rs, update/planner.rs vs api/words.rs, sides.rs, incoming.rs) and said the contract tests compare API replies with the CLI's output, which I used as the byte-for-byte check
  Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record` (escaped with the core's `escaped`) and existing kinds keep their fields; used for the new `serving` record
  Wiki: must-read wiki/pages/core/library/joining.md — `compose_link` refuses what `compose_copy` refuses through the same checks; the `.git` check went into that shared `check_request`
  Wiki: also used wiki/pages/architecture/ports-and-adapters.md, wiki/pages/core/library/template-toml.md
  Wiki: updated wiki/pages/server/local-server.md, wiki/pages/cli/porcelain.md, wiki/pages/core/library/joining.md, wiki/pages/core/library/template-toml.md, wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/resolve.md, wiki/pages/cli/apply-command.md, wiki/pages/cli/update-command.md, wiki/pages/core/rendering/README.md
  Wiki: missing — wiki/pages/testing/e2e.md does not mention `Served::start_porcelain` (outside my scope; noted in local-server.md instead)
  Wiki: saved ~15 min (server/local-server.md: it listed every twin with its file)
- 2026-10-13: dispatched to reviewer, review round 1.
- 2026-10-13: review round 1: CHANGES REQUESTED (blocking: wiki/pages/cli/apply-command.md and unapply-command.md
  still name the removed porcelain word functions; non-blocking: three wiki pages outside scope edited — Leader:
  accepted, they describe the moved code, scope extended to wiki/pages/core/history/** and wiki/pages/core/rendering/**;
  no escaping test of `serving`). Reviewer accepts the `serving <address> <port> <token>` field set; Leader agrees.
  Reviewer's lines:
  Wiki: must-read wiki/pages/server/local-server.md — it listed each twinned helper with its file (words.rs, sides.rs, apply/question.rs, apply.rs, update/planner.rs, incoming.rs); I checked each pair against the new core version
  Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record` (escaped with the core's `escaped`) and existing kinds keep their fields; I used it to judge the `serving` record and to confirm no existing kind changed
  Wiki: must-read wiki/pages/core/library/joining.md — `compose_link` refuses what `compose_copy` refuses through the same checks; I confirmed `check_request` is shared (copy/link.rs:23)
  Wiki: also used wiki/guidelines.md (pages say what the code does; reviewer changes no page), wiki/pages/cli/apply-command.md, wiki/pages/cli/unapply-command.md, wiki/pages/testing/probes/server-probes.md
  Wiki: missing — no page or check catches wiki pages naming functions a change removes (check-wiki.sh checks only front matter and limits); note left in agents/reviewer/moved-helpers-stale-wiki.md
  Wiki: saved ~10 min (server/local-server.md: the twin list made the byte-for-byte comparison direct)
- 2026-10-13: back to the worker, review round 2/3.
- 2026-10-13: round 2 submission 81f4da2 (apply and unapply pages name the core's `name()` methods). Worker's lines:
  Wiki: must-read wiki/pages/server/local-server.md — names the twin helpers that this task merged into the core (used in round 1)
  Wiki: must-read wiki/pages/cli/porcelain.md — every porcelain field goes through `record`, which escapes it; the reason I did not take finding 3
  Wiki: must-read wiki/pages/core/library/joining.md — `compose_copy` and `compose_link` share one name check, `check_request` (round 1)
  Wiki: updated wiki/pages/cli/apply-command.md, wiki/pages/cli/unapply-command.md
  Wiki: cost ~2 min (grep for the removed function names across wiki/pages and docs)
- 2026-10-13: dispatched to reviewer, review round 2.
- 2026-10-13: review round 2: PASS (non-blocking: two wiki lines not wrapped at 120). Reviewer's lines:
  Wiki: must-read wiki/pages/server/local-server.md — it lists the twin helpers by file; I used the list to search for every removed name in wiki/ and docs/
  Wiki: must-read wiki/pages/cli/porcelain.md — every field goes through `record` and is escaped; I accept the worker's reason for not taking round-1 suggestion 3
  Wiki: must-read wiki/pages/core/library/joining.md — copy and link share `check_request`; the round-1 check still holds, since this commit does not touch code
  Wiki: read wiki/pages/cli/apply-command.md, wiki/pages/cli/unapply-command.md, wiki/guidelines.md
  Wiki: saved ~2 min (agents/reviewer/moved-helpers-stale-wiki.md: the grep for removed names)
- 2026-10-13: merged into main (f4c9310); scripts/check.sh ok.
