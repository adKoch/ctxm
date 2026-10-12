---
id: TSK-039
title: "`ctxm resolve`; `ctxm status` shows conflicted files"
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-039-resolve
depends_on: [TSK-015, TSK-030]
scope: [crates/core/src/resolve/** (new), crates/core/src/lib.rs (one line `pub mod resolve;`, shared with TSK-034), crates/core/src/status/**, crates/cli/src/cli.rs and crates/cli/src/commands.rs (the `resolve` lines only; shared with TSK-035), crates/cli/src/commands/resolve.rs, crates/cli/src/commands/status.rs, crates/cli/src/porcelain.rs (new record kinds or values only; shared with TSK-035), tests/e2e/src/** (new fixtures only; shared with TSK-035), tests/e2e/tests/cli_resolve.rs, tests/e2e/tests/cli_status.rs, docs/cli.md (text shared with TSK-035), wiki/pages/cli/** (text shared with TSK-035), wiki/pages/core/history/status-and-diff.md]
wiki:
  - wiki/pages/core/history/ctxm-folder.md   # lock version 2, `conflicted`, how the lock is saved
  - wiki/pages/core/history/project-files.md   # the write plan and the port `resolve` writes through
  - wiki/pages/core/history/update-and-unapply.md   # exit code 2 for conflicts, "only resolve clears it"
  - wiki/pages/cli/library-and-config.md   # where the history lives, `-C`
  - wiki/pages/testing/probes/history-lock-probes.md   # hand-written locks
  - wiki/pages/testing/probes/update-probes.md   # conflicted files an update keeps or drops (reviewer)
  - wiki/pages/testing/probing-refusals.md   # probing each refusal on its own
rounds: { review: 2/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-014; split out of TSK-035 by the Leader)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/history/status-and-diff.md   # closest model: file states and the status command this task extends
- wiki/pages/core/history/update-plan.md   # how a file becomes conflicted (diff3 markers ctxm writes) and that only resolve clears it
- wiki/pages/cli/output-and-exit-codes.md   # --porcelain records, escaping, exit codes 0/1/2

`[worker]`
- wiki/pages/testing/e2e.md   # managed_project fixtures to extend for a conflicted history

`[reviewer]`
- wiki/pages/testing/probes/cli-binary-probes.md   # running the binary, hand-written locks

## Goal
After an update leaves a conflict, the user sees which files are conflicted in `ctxm status`, fixes them, and marks
each done with `ctxm resolve <file>`; ctxm never treats a conflict as resolved on its own (ADR-004, ADR-014).

## Acceptance criteria
```gherkin
Scenario: status shows conflicted files
  Given a project whose history records a file as conflicted
  When `ctxm status` runs
  Then the file is listed as conflicted (in porcelain too), and the exit code is 2 while any conflict is left

Scenario: resolve marks a fixed conflict done
  Given a conflicted file from which the user removed the conflict markers ctxm wrote
  When `ctxm resolve <file>` runs
  Then the history no longer records it as conflicted, `ctxm status` lists it as modified, and no other file or copy
    changes

Scenario: resolve refuses while the markers are still there
  Given a conflicted file that still holds the conflict markers ctxm wrote
  When `ctxm resolve <file>` runs
  Then it is refused with a message naming the file and the marker line, nothing is written, and the exit code is 1

Scenario: refusals
  Given a project with no history, a file that is not conflicted, or a path the history does not list
  When `ctxm resolve` runs
  Then a named error says why, nothing is written, and the exit code is 1
```

## Constraints
- What counts as conflicted and resolved is decided in the core (pure, ADR-002); the write goes through
  `crates/project-fs`; `resolve` records its change through the history's existing save functions (TSK-034 owns
  changes to `crates/core/src/history/**`).
- Output, colours, `--porcelain`, `-C`, exit codes and escaping as built.
- Dependencies per ADR-012.

## Out of scope
- `ctxm update` and `diff --incoming` (TSK-035); `unapply` (TSK-034, TSK-036).

## Testing notes
Build conflicted histories in temporary projects with the e2e fixtures (no `update` command needed); edit files by
hand; check that nothing is written on every refusal.

## Release notes
`ctxm status` shows conflicted files; `ctxm resolve` marks a conflict done once you've fixed it.

## Log
- 2026-10-11: created by the Leader, split out of TSK-035 (librarian flag: wide). Wave 6, in parallel with TSK-034 and
  TSK-035.
- 2026-10-11: references final (librarian 685e9f8). Dispatched to worker (worktree), wave 6.
- 2026-10-12: work interrupted by an abrupt stop; worker resumed. Submission 086e2a4 on task/TSK-039-resolve
  (`FileState::Conflicted`; markers = whole lines `<<<<<<< ours`, `||||||| original`, `>>>>>>> theirs`; status and
  resolve exit 2 while conflicts are left). Leader: the new page wiki/pages/core/history/resolve.md and the edit to
  wiki/pages/testing/e2e.md (outside scope; split forced by the word limit, fixture description) are accepted; the
  history folder's item limit goes to the librarian with TSK-034's new page. Worker's lines:
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — status reads the `rendered` copy first, so a broken history is an error, never a state; kept for conflicted files.
  Wiki: must-read wiki/pages/core/history/update-plan.md — conflicts are written diff3 style (`<<<<<<< ours`, `||||||| original`, `=======`, `>>>>>>> theirs`), and `conflicted` stays set until resolve clears it.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — a field that classifies is a fixed word from a match, and existing record kinds keep their fields, so conflicted became a new state value, not a new field.
  Wiki: must-read wiki/pages/testing/e2e.md — a test that needs another history extends managed_project there; added write_conflicted_project.
  Wiki: also used wiki/pages/core/history/project-files.md, wiki/pages/core/history/ctxm-folder.md
  Wiki: created wiki/pages/core/history/resolve.md (split out because status-and-diff.md went over the 600-word limit)
  Wiki: updated wiki/pages/core/history/status-and-diff.md, wiki/pages/core/history/README.md, wiki/pages/cli/README.md, wiki/pages/cli/output-and-exit-codes.md, wiki/pages/testing/e2e.md
  Wiki: saved ~10 min (project-files.md: compose_update with empty UpdatedFiles writes only the lock)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: `write_conflicted_project` takes 4 arguments, clean-code
  rule 4; non-blocking: diffy glues the trailing markers to a last line with no final newline, so marker detection and
  the wiki's claim miss them; a wrong link in cli/README.md; resolve/tests.rs at 203 lines). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — status reads the `rendered` copy before the disk state, so a broken history is an error; I checked that `file_status` still calls `compare` for conflicted files.
  Wiki: must-read wiki/pages/core/history/update-plan.md — conflicts are marked diff3 style from `diffy` (`<<<<<<< ours`, `||||||| original`, `=======`, `>>>>>>> theirs`); this led me to check diffy's real output (item 2).
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — existing porcelain kinds keep their fields and a classifying field is a fixed word; `conflicted` is a new value from `FileState::name`, and `resolved` is a new kind.
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — hand-written locks use `conflicted = true` only in version 2; used to judge the fixture approach and the not-conflicted refusal.
  Wiki: also used wiki/pages/core/history/project-files.md (compose_update), .claude/rules/clean-code.md
  Wiki: missing — no page says that diffy's trailing markers can be glued to a line without a final newline (topic: conflict marker shapes)
  Wiki: saved ~5 min (update-plan.md: where the marker strings come from) | cost ~10 min (diffy marker output when there is no final newline; probed with a scratch crate)
- 2026-10-12: back to the worker, review round 2/3.
- 2026-10-12: round 2 submission 279639d (`ConflictedFiles` groups the fixture's arguments; trailing markers found at
  the end of a line). Worker's lines:
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — status reads the `rendered` copy first, so a broken history is an error, never a state; still holds for conflicted files.
  Wiki: must-read wiki/pages/core/history/update-plan.md — conflicts are diff3 style from `diffy`; reading the reviewer's note showed only `<<<<<<< ours` is always a whole line.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — existing porcelain record kinds keep their fields (unchanged in this round).
  Wiki: must-read wiki/pages/testing/e2e.md — a test that needs another history extends managed_project; its signature line is updated for ConflictedFiles.
  Wiki: also used /home/adam/projects/context-manager/agents/reviewer/diffy-conflict-markers.md (reviewer's probe of diffy 0.4.2)
  Wiki: updated wiki/pages/core/history/resolve.md (glued trailing markers, diffy example), wiki/pages/cli/README.md, wiki/pages/testing/e2e.md
  Wiki: missing — the glued-marker behaviour of diffy belongs on update-plan.md too (merged update code; the Leader says it is filed separately)
  Wiki: saved ~5 min (reviewer note diffy-conflict-markers.md: exact diffy output, no probe needed)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (all round-1 findings fixed). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/status-and-diff.md — status reads the `rendered` copy before the disk state; not touched this round, still holds.
  Wiki: must-read wiki/pages/core/history/update-plan.md — conflicts are marked diff3 style by `diffy`; used to check that `<<<<<<< ours` is always at a line start and the other markers can be glued.
  Wiki: must-read wiki/pages/cli/output-and-exit-codes.md — existing porcelain kinds keep their fields; unchanged this round.
  Wiki: must-read wiki/pages/testing/probes/cli-binary-probes.md — hand-written locks use `conflicted = true` only in version 2; the fixture approach is unchanged.
  Wiki: also used /home/adam/projects/context-manager/agents/reviewer/diffy-conflict-markers.md, .claude/rules/clean-code.md
  Wiki: missing — update-plan.md does not say that diffy's trailing markers can be glued to a line (filed separately by the Leader as `conflict-markers-glued-without-final-newline`)
  Wiki: saved ~5 min (own note diffy-conflict-markers.md: no second probe needed)
