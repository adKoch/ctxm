---
id: TSK-030
title: "`ctxm status` and `ctxm diff` — what changed in a project since ctxm wrote it"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-030-status-and-diff
depends_on: [TSK-013, TSK-027, TSK-028]
scope: [crates/core/src/status/** (new), crates/core/src/lib.rs (one line `pub mod status;`, shared with TSK-014), crates/cli/Cargo.toml (the `ctxm-project-fs` dependency line), Cargo.lock, crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `status` and `diff` lines only), crates/cli/src/commands/status.rs, crates/cli/src/commands/diff.rs, crates/cli/src/porcelain.rs (new record kinds only), tests/e2e/tests/cli_status.rs, tests/e2e/tests/cli_diff.rs, docs/cli.md, wiki/pages/cli/**, wiki/pages/core/history/**]
wiki:
  - wiki/pages/core/history/project-files.md   # reading managed files and copies through the port
  - wiki/pages/core/history/write-refusals.md   # symlinked managed files must be reported, never read through
  - wiki/pages/cli/library-and-config.md   # where the project is found, `-C`, the history location
  - wiki/pages/architecture/project-fs-adapter.md   # the adapter the CLI builds (`ProjectDir`)
  - wiki/pages/testing/e2e.md   # tester: temporary projects, running the binary
  - wiki/pages/testing/probes/cli-binary-probes.md   # reviewer, tester: closed pipes, hostile names, terminal output
  - wiki/pages/testing/probes/history-lock-probes.md   # reviewer: corrupt locks and missing copies
  - wiki/pages/testing/probes/bom-probes.md   # only if the diff touches BOM bytes
rounds: { review: 1/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-014; re-cut of TSK-014 by the Leader)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/cli/output-and-exit-codes.md   # closest model: porcelain, the one escaping function, exit codes, `Output::line`
- wiki/pages/core/history/ctxm-folder.md   # the lock, base and rendered copies the comparison reads; `MissingCopy`

[worker, reviewer]
- wiki/pages/core/history/project-files.md   # the read side of the port; the core stays pure

## Goal
In a project ctxm manages, `ctxm status` tells the user which managed files they changed, which are missing and which
are as ctxm wrote them, and `ctxm diff` shows those local changes, so they know what an update would have to keep
(ADR-004, ADR-014 §2).

## Acceptance criteria
```gherkin
Scenario: status lists every managed file with its state
  Given a project with a history of three managed files, one edited locally and one deleted
  When `ctxm status` runs
  Then it names the applied template and its commit, and lists each file as unchanged, modified or missing; with
    `--porcelain` each is one stable tab-separated record

Scenario: diff shows local changes
  Given a managed file edited locally
  When `ctxm diff` (or `ctxm diff --local`, or `ctxm diff <file>`) runs
  Then it prints a unified diff from what ctxm wrote to what is on disk, for that file or every changed file, and
    nothing for unchanged files

Scenario: a project without a history
  Given a folder with no `.ctxm/`
  When `ctxm status` or `ctxm diff` runs
  Then a short message says the project is not managed by ctxm, and the exit code is 1

Scenario: a broken history is reported, never guessed
  Given a `.ctxm/ctxm.lock` that cannot be read, or a stored rendered copy that is missing
  When `ctxm status` runs
  Then a named error says which, and no file is changed

Scenario: invisible characters cannot hide in output
  Given a managed file whose local edit adds a right-to-left override and a zero-width space
  When `ctxm diff` prints it
  Then those characters are shown escaped and the lines keep their structure (ADR-014 §4)
```

## Constraints
- Reading only: neither command writes anything, `.ctxm/` included.
- The comparison logic lives in the core (pure, ADR-002); the CLI reads files through `crates/project-fs`.
- Output style, exit codes, colours and `-C` as built in TSK-027 (ADR-014 §4–5); one escaping grammar (TSK-029).
- `diff --incoming` (what an update would bring) is TSK-015's; here it is refused with a message that says so.
- Dependencies per ADR-012.

## Out of scope
- Conflicts and `resolve` (TSK-015); the `apply` command (TSK-031).

## Testing notes
Build histories in temporary projects through the core (no `apply` command yet); edit, delete and corrupt files
by hand and observe both commands, with and without `--porcelain`.

## Release notes
`ctxm status` and `ctxm diff` show what you changed in managed files.

## Log
- 2026-10-11: created by the Leader from the TSK-014 re-cut. Milestone 3, wave 3, in parallel with TSK-014 and TSK-032.
- 2026-10-11: librarian batch 3a68df1 set `wiki:` and Must read. Dispatched to worker (worktree), wave 3 in parallel.
- 2026-10-11: submission 5503bb9 on task/TSK-030-status-and-diff (worker's choices for the reviewer: a symlinked
  managed file is `unreadable` in status (exit 0) and fails diff (exit 1); state compares content only, not the x
  bit; diff content escaped with `escaped_keeping_lines`, tab as `\u{9}`). Worker's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — writes go through `Output::line` (closed pipe → quiet exit 1), and porcelain adds kinds without changing existing ones, so I added `applied` and `file`
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — local edits are diff(rendered, current), and a missing rendered copy is `HistoryError::MissingCopy`, never a state
  Wiki: must-read wiki/pages/core/history/project-files.md — `load_history` and `read_rendered` go through the port, and the core stays pure; `MemoryProject` is the test double
  Wiki: also used wiki/pages/core/history/write-refusals.md, wiki/pages/architecture/project-fs-adapter.md, wiki/pages/cli/library-and-config.md, wiki/pages/testing/probes/cli-binary-probes.md, wiki/pages/testing/probes/history-lock-probes.md
  Wiki: created wiki/pages/core/history/status-and-diff.md
  Wiki: updated wiki/pages/core/history/README.md, wiki/pages/cli/README.md, wiki/pages/cli/output-and-exit-codes.md (description only, no rule lines)
  Wiki: saved ~15 min (cli/output-and-exit-codes.md, core/history/ctxm-folder.md) | cost ~5 min (whether a multi-line escaping helper exists: found `escaped_keeping_lines` in library/paths.rs, not described in the wiki before; now in status-and-diff.md)
  Proposed: records/build/software-development-and-management/proposed/e2e-managed-project-fixture.md
- 2026-10-11: dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: PASS (non-blocking: read failures print "could not write …" through
  `ProjectError::Failed` → proposed; a `reviewed:` date one day ahead). Reviewer accepted the worker's exit codes
  (status 0 with an unreadable file, diff 1) and content-only comparison. Reviewer's lines:
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — writes go through `Output::line`: closed pipe → quiet exit 1, other write errors → `error: cannot write the output`; probed both for status and diff
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — a missing `rendered` copy is `HistoryError::MissingCopy`, never a state; local edits are diff(rendered, current)
  Wiki: must-read wiki/pages/core/history/project-files.md — **Rule (ADR-002):** the core knows no adapters; status/ uses only the `ProjectFiles` port and `MemoryProject` in tests
  Wiki: read wiki/pages/testing/probes/cli-binary-probes.md, wiki/pages/testing/probes/history-lock-probes.md
  Wiki: missing how to build a managed project by hand for probing before `apply` exists (noted in agents/reviewer/status-diff-probes.md)
  Wiki: saved ~10 min (cli-binary-probes.md) | cost ~5 min (lock file layout to hand-write a probe project; found in ctxm-folder.md and lock.rs)
  Proposed: records/build/software-development-and-management/proposed/project-read-error-says-write.md
