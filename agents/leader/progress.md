# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- 0.4 RELEASED: v0.4.0 tagged 2026-11-06 on 57b21a2 (owner "ok approved"). REQ-004 done, v0.4 plan closed. For 0.5 planning: summary check becomes an error (owner-approved); proposed/wiki-full-folders-0.5.md; known limits in REL-v0.4.0-rc.1.md. Always git checkout main before committing records after a tester run.
- 0.5 (2026-11-09): REQ-005, plan, ADR-020 approved. TSK-111 MERGED (1466368). TSK-110 MERGED. TSK-105 working. Guidelines Checks change done (a6f1f0e). For the next librarian maintenance batch: TSK-110 reviewer suggestion 3 (worktree-shell line from packaging/gotchas.md to working-in-worktrees.md). After TSK-105 merges: add its JSON page to Must read of TSK-106/107; wave 2 = TSK-106, TSK-108, TSK-109.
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
