# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): all tasks merged (last TSK-036, 2026-10-12, main ad44dae). Milestone 3 test running (tester; brief built from Goal/AC/Testing notes/wiki/Must read only, plus DEF-001 retest); librarian maintenance batch running. Next: demo summary to the owner, then milestone 4.
- Inbox: rendering-resource-limits (before subscriptions), reserved-paths-research (later, ADR-015).

## Dispatching note
Since 2026-10-12 the project agent types (`worker`, `reviewer`, `tester`, `librarian`) load directly. Relay
submissions verbatim. Pair concurrent tasks only when their files don't overlap; name shared registration lines in
both items; the second to merge brings main in. After a quota stop, resume interrupted agents with SendMessage
(transcripts survive) after checking their worktrees.

## Open with the owner
- (none)

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included.
- Check a task's scope against the code merged before it starts.
- Test files near the 200-line limit block parallel tasks: split them first (TSK-008 did this for Markdown).
- Reviewers' probe crates find what vectors miss; keep asking for edge-case probes on data-safety code.
- Commit agents' uncommitted notes in the main checkout before any `git merge` there: `git merge --abort` reset the
  reviewer's tracked note update (TSK-006 round 2, 2026-10-11). And check `git merge-tree` for conflicts before
  merging a task branch; a conflict goes back to the worker.
