# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- Milestone 5: TSK-021, 048, 049, 050, 051, 052 merged and pushed. Owner chose the LGPL source archive (2026-10-13). TSK-053 (packaging wording) with worker, wave 3. NEXT: TSK-053 review → merge; then final testing (scope review first), librarian maintenance + release review (reviewer notes: codemirror-history-inverted-effects, markdown-section-merge-line-ending-probe, toml-mixed-line-ending-probe, stale-base-check-failure; missing release-binary/relink probe recipe per TSK-021 Log; doc-comment convention gap), RC.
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
