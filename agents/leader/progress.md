# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- 0.3: merged TSK-068..072; milestone 1 test PASSED. IN FLIGHT (wave 3): TSK-074 (template description UI), TSK-076 (library corrections), TSK-077 (API docs, stub samples, bad-name 400). NEXT: review/merge each; wave 4 TSK-073 (Compose; after 074); milestone 2 test (069,070,072,073,074,076,077); librarian maintenance (agents/reviewer notes); TSK-075; final test; RC. Always git checkout main before committing records after a tester run.
- Inbox: rendering-resource-limits (before subscriptions), reserved-paths-research (later, ADR-015).

## Dispatching note
Since 2026-10-12 the project agent types (`worker`, `reviewer`, `tester`, `librarian`) load directly. Relay
submissions verbatim. Pair concurrent tasks only when their files don't overlap; name shared registration lines in
both items; the second to merge brings main in. After a quota stop, resume interrupted agents with SendMessage
(transcripts survive) after checking their worktrees.

## Open with the owner
- (none)

## Lessons
- The tester switched the main checkout to its own branch (test/m3); later commits by others landed there. Check `git branch --show-current` before committing; tell the tester to use a worktree.
- Relay submissions to the reviewer verbatim, `Wiki:` lines included.
- Check a task's scope against the code merged before it starts.
- Test files near the 200-line limit block parallel tasks: split them first (TSK-008 did this for Markdown).
- Reviewers' probe crates find what vectors miss; keep asking for edge-case probes on data-safety code.
- Commit agents' uncommitted notes in the main checkout before any `git merge` there: `git merge --abort` reset the
  reviewer's tracked note update (TSK-006 round 2, 2026-10-11). And check `git merge-tree` for conflicts before
  merging a task branch; a conflict goes back to the worker.
