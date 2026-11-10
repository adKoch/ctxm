# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- 0.4 RELEASED: v0.4.0 tagged 2026-11-06 on 57b21a2 (owner "ok approved"). REQ-004 done, v0.4 plan closed. For 0.5 planning: summary check becomes an error (owner-approved); proposed/wiki-full-folders-0.5.md; known limits in REL-v0.4.0-rc.1.md. Always git checkout main before committing records after a tester run.
- 0.5 (2026-11-10): MERGED TSK-105..111, 113..119; milestones 1 and 2 PASSED. Owner: sub-table fix "Yes, in 0.5" → TSK-120; correction TSK-121 (shared whole-file conflict), both wave 8. Librarian 1a6733c done; TSK-121 MERGED (f9bf0de); TSK-120 submitted 5f051f5, in review round 1/3. Owner: emptied dotted table "Fix in 0.5" → write TSK-122 from proposed/toml-emptied-dotted-table-vanishes.md after TSK-120 merges (approved_by owner), librarian references, worker. Librarian notes from TSK-121 review in its Log. Whitespace loss: owner "Later release". Probe home tests/probes/: owner "Leave as is". Then final testing, librarian release review, TSK-112, RC.
- Inbox: rendering-resource-limits (before subscriptions), reserved-paths-research (later, ADR-015).

## Dispatching note
Since 2026-10-12 the project agent types (`worker`, `reviewer`, `tester`, `librarian`) load directly. Relay
submissions verbatim. Pair concurrent tasks only when their files don't overlap; name shared registration lines in
both items; the second to merge brings main in. After a quota stop, resume interrupted agents with SendMessage
(transcripts survive) after checking their worktrees.

## Open with the owner
- (none)

## Lessons
- Run scripts/check.sh after a merge and push only if it passes (never chain push after the check). 2026-11-09: test/0.5-m2 merged with a rustfmt diff and was pushed; fixed by the tester.
- A format task with golden vectors needs crates/core/tests/vectors/operations.rs (the harness) and the operation lists (tests/vectors/README.md, wiki development/golden-vectors.md) in scope: TSK-105 and TSK-106 both stopped on it.
- The tester switched the main checkout to its own branch (test/m3); later commits by others landed there. Check `git branch --show-current` before committing; tell the tester to use a worktree.
- Relay submissions to the reviewer verbatim, `Wiki:` lines included.
- Check a task's scope against the code merged before it starts.
- Test files near the 200-line limit block parallel tasks: split them first (TSK-008 did this for Markdown).
- Reviewers' probe crates find what vectors miss; keep asking for edge-case probes on data-safety code.
- Commit agents' uncommitted notes in the main checkout before any `git merge` there: `git merge --abort` reset the
  reviewer's tracked note update (TSK-006 round 2, 2026-10-11). And check `git merge-tree` for conflicts before
  merging a task branch; a conflict goes back to the worker.
