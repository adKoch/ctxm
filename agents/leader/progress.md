# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4 (server, web UI): TSK-017, TSK-046, TSK-019, TSK-018 merged (9128b64). Wave 4: TSK-020 (web UI projects + merge view) and TSK-047 (corrections from TSK-018: shared helpers, `.git` names, serve --porcelain record) — references 81b4d01; both dispatched to workers (worktrees) 2026-10-13 — TSK-020 worker agent af337b6171dda05d6, TSK-047 worker agent a572ccce0d3a95fbb; NEXT: review each submission. Librarian follow-ups for maintenance after TSK-047: trim local-server.md (594 words), check api-contract.md compose_link bullet, testing/probes/ at 10 items. Then the milestone 4 test (retest DEF-002, real-browser check of the UI incl. CodeMirror style attributes under the CSP), librarian maintenance, demo summary.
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
