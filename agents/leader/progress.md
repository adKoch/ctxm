# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- 0.4 APPROVED (v0.4-plan.md, REQ-004, ADR-019). Task items TSK-081..088 written (088 proposed until after final test). TSK-081 MERGED 5b10d00. TSK-089 (shared name check correction) added, wave 2 beside 082. TSK-089, TSK-082 MERGED. TSK-090 (library-git corrections) added, wave 3. TSK-090, TSK-083 MERGED. TSK-091 (fix: empty new template not stored; CLI refuses template new w/o description until then) + TSK-092 (porcelain correction) wave 4. MILESTONE 1 TESTED PASS (573f3ee), tests merged. TSK-094, TSK-093 MERGED (093 unsaved-changes gap accepted as documented → RC trade-offs). TSK-095 correction triaged (wave 5 beside 085). M1 maintenance done 786b1fb. TSK-095 MERGED. TSK-085 MERGED. TSK-086 MERGED. TSK-096, TSK-087 MERGED. TSK-098 triaged. TSK-097, TSK-098 MERGED. ALL M2 TASKS MERGED. M2 TESTED: DEF-004 → TSK-099 (defect 1/3). TSK-099 MERGED (DEF-004 fixed, retest at final). TSK-101, TSK-100 MERGED; TSK-102 CANCELED. RELEASE SCOPE DONE. Maintenance + release review done d1ac7bd. IN FLIGHT: final testing (tester, 1238aca, package scratchpad final-test.md, DEF-004 retest) + TSK-103 worker (comment/docs). OWNER: summary check error from 0.5 (approved; 0.5 plan). Then TSK-088 (version), tag v0.4.0-rc.1, REL-v0.4.0-rc.1.md. Edit placement settled (Entries card). Next: M2 maintenance (librarian), triage proposed/web-test-key-and-name-helpers.md, final testing, release review, TSK-088, RC. Then milestone 2 test. TSK-097 after 087 (librarian recheck first). Then milestone 2 test (084,085,086,087,093,094,095,096,097). OWNER: Edit button in Entries card vs page header (asked). M2 triage: proposed/client-test-recording-helper.md. After 085 merges: librarian recheck 086/087 Must read (editor page first). NEXT: M1 librarian maintenance batch when no task in flight (regroup core/library, core/, cli/ folders; authoring.md length; 12 pages without summary; guidelines §Checks proposal; writing-copies "once"). TSK-084 MERGED (owner approved API 0.3.0). IN FLIGHT also: TSK-093 worker, TSK-094 reviewer. OWNER: API 0.3.0 held until TSK-084 review PASS — ask again then. NEW: TSK-093 (API draft marks, after 084, before 085), TSK-094 (check-wiki summary warning) — both in the plan table; refs done (7342b7d); TSK-094 dispatched; TSK-093 waits for TSK-084 merge. TSK-085 now waits for TSK-093 (waves renumbered: 085 w5, 086 w6, 087 w7, 088 w8). Then milestone 1 test (081,082,083,089,090,091,092). M1 maintenance also: authoring.md over 570 words; git-write helper pages after TSK-090. M1 maintenance: regroup core/library/ (proposed/wiki-core-library-folder-full.md). NEXT: wave 1 TSK-081 (core author plan) → 082 (git store) → 083 (CLI) + 084 (API) → milestone 1 test → 085 → 086 → 087 → milestone 2 test → final test → 088 → RC. Always git checkout main before committing records after a tester run.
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
