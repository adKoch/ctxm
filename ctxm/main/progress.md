# main: resume point

## Now (2026-11-29): after v0.8.0, planner sizing (AD-REQ-010)
- v0.8.0 released (cba34a58). Discussion: `ctxm/discussions/2026-11-29-context-resets.md`; main's proposal
  `ctxm/discussions/2026-11-29-planner-proposal.html` (owner: "that sounds good").
- Library REQ-010 APPROVED by the owner 2026-11-29 ("Approve")
  (`/home/adam/projects/ai-directives/main/requests/REQ-010-planner-sizing/request.md`); doc map questions 1-3 open.
- Planned: `ctxm/plans/AD-REQ-010.md` (planner `AD-REQ-010-plan` done). 1 work item A1 (L), then main's steps A3-A8.
  main answered Q-M2 (release example in scope), Q-M3 (paper plan in L's request folder). To the owner: Q-O1 (first
  release versions: owner "All 0.1.0"; godot/game-code stay on commit pins) and Q-M1 (owner: "Only REQ-010's change").
  Proposals saved: `claude-md-next-request-stale`, `library-scratch-apply-helper`.
- A1 MERGED in L (ed39a08, 3 rounds; L check passed on main 123s; pushed; worktree and branch removed). Round-3 nit saved as proposal `planner-guide-work-item-sentence`. History: round 1 e7f54f7: reviewer PASS (0 findings); inspector 1 blocking + 6 nits, problem-solver fixed 1, 3-7 in 73d1883 (check passed; Docs: no definition of "domain" in agents-base); inspector r2: 0 blocking, 1 nit (count of fix/main/planner lines) + noted the release example's joined 1C line; main holds the merge for one fix round 2 with these and the owner's answer on nit 2; nit 2: owner "One item across domains" (recorded in the request). Fix round 2 5fabb09; inspector r3: 0 blocking, 1 nit. Proposal `claude-md-proposals-one-item`. v0.8.1 (another main session) holds 7A, 7C, 7G, 7H, 7L in P and AD-F1 in L.
  The 3-worker limit counts both.
- A3 DONE: store ~/projects/ctxm-templates commit 1bcca7b `AD-REQ-010: planner sizing` (problem-solver carried the agents-base guide hunk by hand, no AD-REQ-009 text), `git diff 907e900` = the 6 A1 files; pushed.
- A4 DONE: all 11 released at 0.1.0 (owner "Release if files match": fresh dry run before each, file list = store fragments, nothing code-running). Store pushed with tags. `ctxm library status`: only game-code and godot never released.
- A5-A7 DONE: update applied (owner "Apply it"), 7 templates at 0.1.0, only planner.md and planner-guide.md changed; `ctxm status` exit 0; check.sh passed (94s); commit 6007b304 pushed.
- AD-REQ-011 (direct, owner "do it as if directly", then "Publish and update"): library b95a416; store 88b29fd; agents-base@0.2.0 and the chain (agents-metawork, coding, release-planning, rust, cli, multi-component, network-security, web-ui) at 0.1.1 by moving each link to the latest; store pushed. Applied here (owner "Apply it"; plan 2cba1fbc, identical to the shown 1b522931 after the store moved): only CLAUDE.md. Left: agents-base links ctxm@0.1.0 while ctxm@0.2.0 exists (released by someone else 15:15); game-code, godot link older.
- Next: A8, the planner's paper cut of Milestone 4 on the new text. This session's planner role was loaded before the update, so per the plan it runs from a session opened after it.
- Done: librarian `AD-REQ-010-map`, doc map `.../REQ-010-planner-sizing/doc-map.md` (no wiki change). Its prompt
  opened "Task name:", not ``Task: `<task name>` ``; the collector may miss it. Its 4 gaps/questions are with the
  owner. Fact for question 4: the v0.8 plan's Milestone 4 items are `REQ-010-4*` (35 mentions); CLAUDE.md line 156
  still says "the next request is REQ-011" (the project's own layer, stale since REQ-010..013 exist).
- Next: on approval, `planner` with the set and its doc map (run `AD-REQ-010-plan`); plan saved to
  `ctxm/plans/AD-REQ-010.md`.
- Not in scope, may come as its own request: fix loop to the same worker, proposals into a sweep, main's bookkeeping.
- Everything below is history up to v0.8.0.

## Now (2026-11-22): release 0.8, milestone 1 ending
- ctxm runs on its templates (library commit 907e900); `records/` and `agents/` are the archive up to 0.7.0.
- Prompts (main, 2026-11-27, Q-O13): every dispatch opens with ``Task: `<task name>` ``, the form the collector reads.
- Models (owner 2026-11-27): until 2026-11-28 18:00 (owner: the week's limit resets then), start `inspector` and `foundation-worker` with model opus (they are Fable in their files); from then back to the files' models.
- Plan: `ctxm/plans/v0.8.md`, planner run `v0.8-resort` (ec414e4a), after the owner's whole-replan request and
  AD-REQ-009 amendment 1 (no back-fill, approved). No dated chain. main's answers Q-M1..Q-M9 at the plan's end. Owner
  decisions: `ctxm/discussions/2026-11-20-migration-and-0-8.md` and `2026-11-21-template-metrics.md`.
- Milestone 1 DONE (1A-1E, 1G-1I, 1L-1N, 1P, 1Q, 1R merged; T-1 passed REQ-012 req. 1-3; its 2 defects fixed by 1Q,
  1R; W1 027270ea; own-layer rule 5 applied c215080d). check.sh ~70 s, audit 0 vulnerabilities. Milestone 1 task
  folders deleted; T-1 leftovers in `ctxm/tmp/v0.8-T-2/` for T-2 and the final test.
- In flight (worktrees `../context-manager-wt/<task>`, from c215080d):
- Merged: `REQ-010-3A-version-model` (31600255, 1 round).
- Merged: `REQ-011-2B-apply-draft-var` (1 round).
- Merged: `REQ-010-3T-release-fixtures` (e76c61a8, 1 round; nits to 3C and W2).
- Merged: `REQ-010-3B-versions-port` (3695a147, 2 rounds; r2 nits to 3E, 3C, 3G, W2). Q-O11 answered: "Accept the limit".
- Merged: `REQ-012-2E-budget-tests` (da5c88e1, 2 rounds; r2 nit 2 to 2H, others a proposal). 2F and 2J now free to start (next slots).
- Merged: `REQ-011-2C-own-part-defaults` (73a41f82, 1 round; nits to 4A, T-2, W2). 3K waits for 3C.
- Merged: `REQ-010-3C-git-tags` (ffcc58a8, 2 rounds; r2 nits to 3G, 3F, W2).
- Merged: `REQ-012-2F-default-shell-check` (649bb988, 2 rounds; r2 nits to 2G, 2H; Q-O15 to the owner).
- Merged: `REQ-012-2J-browser-pipe` (43a50054, 2 rounds; r2 nits to 5T, W2).
- Merged: `REQ-010-3K-releases-reach-readers` (0945268a, 2 rounds; r2 nits to 3D, W2).
- Merged: `REQ-010-3D-follow-versions` (5fbfd324, 2 rounds; r2 nits to 3E, W2; proposal `open-each-release-once`).
- Merged: `REQ-012-2G-audit-followups` (1bb6102e, 2 rounds; r2 nits a proposal `audit-scan-names-and-tool-list`; Docs to W2).
- Merged: `REQ-010-3E-release-plan` (c9682eac, 2 rounds; proposals `one-template-overlay-store`, `split-library-tests-module`, `releases-read-checked-name`, `version-suffix-accessor`, `fingerprint-own-module`, `release-name-check-read`).
- Merged: `REQ-012-2H-lint-script-mjs` (b0c3b766, 3 rounds; r2 nits to 5T; proposal `scripts-tsconfig-strict`; Docs to W2: development/scripts.md, development/web/README.md).
- Merged: `REQ-012-2I-shell-flake-hash` (ab49ab3c, 2 rounds; r2 nit and Docs to W2). 2A-2J all merged.
- Merged: `REQ-010-3F-library-status-core` (f9790eaa, 2 rounds; r2 nits to 3I, proposals `status-r2-nits`, `one-line-error-escape`, `library-error-plan-refusal`).
- Merged: `REQ-010-3G-git-release` (eb4cca6b, 2 rounds; r2 nits proposal `release-r2-nits`; proposals `rollback-failures-visible`, `open-error-unreadable-pin`, `release-head-switch-refusal`, `template-toml-partial-write`).
- Merged: `REQ-010-3H-template-release` (6af1b8b1, 3 rounds; r3 nits proposal `release-marks-r3-nits`). Out-of-plan `v0.8-closed-stdout` merged (fe142783, 3 rounds).
- Merged: `REQ-010-3I-library-status-cli` (33578e69, 2 rounds; r2 nits proposal `status-cli-r2-nits`). 3A-3K all merged.
- T-3 passed (33578e69, no defect; observations proposal `t3-observations`).
  - `v0.8-W2` merged b949ace5.
- T-2 passed (ab49ab3c). Its 2 defects fixed and merged: `REQ-011-T2-unapply-refusals` (307344d7, 1 round; nits proposal `unapply-refusal-r1-nits`; proposals `render-errors-name-variables`, `lock6-template-lost-way-out`); retest at T-3 or the final test (caselist in `ctxm/tmp/v0.8-final/`).
- Merged: `REQ-011-2A-draft-values` (1 round).
- Merged in the library: `AD-REQ-009-A3-library-check` (b53d0b8, 2 rounds; r2 nits to AD-A5).
- Merged in the library: `AD-REQ-009-A5-collector-tasks` (3ebf72c, 2 rounds; r2 nits to AD-B1; Q-O12 asked again with r2's findings 1, 2).
- Merged in the library: `AD-REQ-009-B1-collector-rollups` (7105839, 3 rounds; r3 nits saved as proposal `collector-r3-nits`). AD-B3 may start.
  - `AD-REQ-009-B3-compare-setups` (library): submitted f5c6638 on 7105839; AD-B4 reviewer PASS (0 findings); inspector 4 blocking + 10 nits; fix round 1 done (00ef49c); inspector r2: 0 blocking, 6 nits (nit 4 accepted, others proposal `compare-r2-nits`). Merges only after Q-O17 (r1 finding 4). Proposals `library-hidden-characters-lint`, `compare-unsearchable-folder`. Proposals `library-tools-sleep`, `metrics-jq-shared-seam`. Q-O16 to the owner (escaped defects and owner questions per plan, not per item). Proposals `compare-collector-readme-step`, `compare-front-pages`.
- Owner 2026-11-22: proxy for the refresh "No, direct only".
- Owner 2026-11-27 delegated 0.8's decisions to main ("do what you deem optimal … Do this instead of asking"): decisions in `ctxm/main/decisions-0.8.md`, a report at the RC.
- Main decides (delegation): Q-O10 after 4A (the metrics fingerprint per template; blocks AD-A8 only).
- Waits on the owner: proposals in
  `ctxm/proposals/` still open (terminal-handover-tool, nix-formatter-check, browser-check-variable-prefix,
  nix-rule-3-update-nixpkgs, library-draft-show-doc). The library's REQ-009 request set (with amendment 1) is
  uncommitted in ai-directives main: the library session's to commit.
- 2026-11-21 game migrations DONE: sling-defender 42af9aff, turn-defender 0d106026 on `main` (game-code, nix, own
  Project section; old setup in `agents/pre-templates/`; wiki in `ctxm/wiki/`, 800 words). Left for each game's own
  session (owner's call): its resume point `agents/leader/progress.md` → `ctxm/main/progress.md`, the librarian seed
  batch; turn-defender's untracked `.codex/`, `AGENTS.md`, `diff.out`, `agents/leader/for-0.9.md`; the full
  selective check (turn-defender's hit the 300 s budget; one e2e timing failure, `test_v05_pause_frame_timing`).

- 2026-11-21 learning from sightings (`ctxm/discussions/2026-11-21-learning-from-sightings.md`): owner "Draft
  request set" → REQ-013 draft `ctxm/requests/REQ-013-learning-from-sightings/` (no release). Librarian map
  `REQ-013-map` done (proposal `known-hazards-page-timing`). Owner: "I didn't mean to stop specifically this
  situation" → REQ-013 rewritten as a general learning loop (pkill = worked example); re-map `REQ-013-map` done (no pages written; 3 gaps to the owner).
  PARKED (owner "let's add it for potential changes for after current release is done so that it could be put into
  new librarian version"): blocks nothing in 0.8. After 0.8: take it to the template library as input for a new
  librarian version; then its open questions (without/with-owner split; pkill prevention now or with the loop) and
  the librarian's gaps (outline topic, which agent loads which rule) go to the owner.

## Next steps (release 0.8)
1. Each submission: inspector ∥ reviewer (from 1C's merge on, the reviewer also runs `scripts/audit.sh`).
2. Follow the plan's "Waves" and slot priority: fixes in review first, then 1M, 1N, 1P and the core chain, then the rest.
3. Run the plan as `CLAUDE.md` says (at most 3 workers, inspector ∥ reviewer, milestone tests, final test, RC in
   `ctxm/releases/`).

## Known gaps (from the seed batch, left as they are)
- Contract versioning has no rule for major or patch bumps; the behaviour glossary is empty; wiki folders do not
  mirror the code folders one to one.

## History (the Leader's notes, before the templates)

## Then (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 done: all tasks merged, milestone test passed except DEF-001 (fixed, merged 6a80ff5; retest at milestone 3).
- Milestone 3 (ADR-014): done (DEF-002 fixed, retest at milestone 4).
- Milestone 4: DONE 2026-10-13 (tested; DEF-002 closed). Owner agreed to all 4 recommendations (recorded in v0.1-plan).
- 0.4 RELEASED: v0.4.0 tagged 2026-11-06 on 57b21a2 (owner "ok approved"). REQ-004 done, v0.4 plan closed. For 0.5 planning: summary check becomes an error (owner-approved); proposed/wiki-full-folders-0.5.md; known limits in REL-v0.4.0-rc.1.md. Always git checkout main before committing records after a tester run.
- 0.5 / 0.5.1: DONE. v0.5.1 tagged on 43f17ee (owner "Approve", 2026-11-12). Next: 0.6 requirements with the owner (wiki proposals for 0.6, line-width rule, toml-taken-item-loses-whitespace; possible: array identity keys such as hook matcher, CLI way to change a file already in a template). Lesson: the tester may switch the main checkout to a test branch; check `git branch --show-current` before committing records while it runs.
- 0.6 STARTED 2026-11-16: REQ-006 approved (inherits-from list in web UI, coloured direct/indirect/fork). v0.6-plan milestone 1: TSK-131 (API lineage, wave 1) → TSK-132 (UI, wave 2). TSK-131 merged ce69ed9, TSK-132 merged f479151 (both PASS). Milestone 1 tested (pass), librarian batch done (93d210c). Owner "Drop it" → TSK-133 (milestone 2) merged 77ae781, tested pass. REQ-006 fully delivered. Owner "Release 0.6 now": TSK-134 version 0.6.0 merged 587d3f5, final test PASS, tagged v0.6.0-rc.1; owner requested change (REQ-006 amendment 1: direct open / indirect closed sections) → TSK-135 merged f34efe4, final test PASS, tagged v0.6.0-rc.2; owner change (amendment 2: no direct/indirect pills) → TSK-136 merged 76ad434, final PASS, tagged v0.6.0-rc.3 on bf6a1a8 (pushed), REL-v0.6.0-rc.3.md awaiting owner acceptance → then tag v0.6.0 on bf6a1a8, close plan, REQ-006 done. "ok, but …" from the owner = change request, not approval. 2026-11-17: owner added REQ-007 (sort by inheritance + library graph) to 0.6 → rc.3 superseded; TSK-137..142 merged; DEF-006/007 found and closed; final test round 2 PASS on 895f318; tagged rc.4; owner changes (REQ-007 amendment 1) → TSK-143/144; rc.5 superseded by REQ-008 (outline + network, ADR-021 d3-force) → TSK-145..148; tagged rc.6; owner changes (REQ-008 amendment 1: no "also under", hover-only underline) → TSK-149, TSK-150 (correction); final PASS on ac4a3b5; tagged v0.6.0-rc.7; owner accepted 2026-11-17 → v0.6.0 tagged on d0f2e27 (pushed); plan and REQ-006/007/008 done. 0.6 RELEASED. The earlier 0.6 candidates move to 0.7 planning.
- Inbox: rendering-resource-limits (before subscriptions), reserved-paths-research (later, ADR-015).
- After 0.8: REQ-013 (learning from sightings) → template library, new librarian version (owner 2026-11-21).

## Dispatching note
Since 2026-10-12 the project agent types (`worker`, `reviewer`, `tester`, `librarian`) load directly. Relay
submissions verbatim. Pair concurrent tasks only when their files don't overlap; name shared registration lines in
both items; the second to merge brings main in. After a quota stop, resume interrupted agents with SendMessage
(transcripts survive) after checking their worktrees.

- 0.7 STARTED 2026-11-18: REQ-009 approved (0e9b881). v0.7-plan (3 milestones, TSK-151..164), ADR-022 (6be0eed).
  Librarian references for 151/152 (24aa9eb). TSK-151 merged (f8a9a3d5), TSK-152 merged (7db11eaf). Merged: 151, 152, 153 (080378e2), 157, 165 (9b32fc0d, correction), 158 (b9c14a8e). 154 (90317288), 159 (0557a10d), 155 (eb0ed481) merged. 160 merged (06d82d48). 156 merged (3c2f7565). 166 (e3eab153), 168 (244aa401) merged: MILESTONE 1 COMPLETE. Milestone 1 TESTED (pass, dda02024). 167 merged (0311f2f5). Maintenance batch 69daa9ff, references d5b60060. 161 (cb6c0f5d), 169 (8672563f) merged. 170 (b74ce88e), 171 (826c63e5) merged: MILESTONE 2 COMPLETE. Milestone 2 TESTED (pass, 5615fb27). 162, 172, 173, 163 (874bbed4) merged: MILESTONE 3 COMPLETE. Milestone 3 TESTED (pass, 443503e7). 164 merged (09e1400a). Final testing PASSED (beffcf51); librarian release review done (4a6d59b7). **0.7 RELEASED** (owner "ok, release approved", 2026-11-19; v0.7.0 on the rc.1 commit). Next: 0.8 planning when the owner asks (REQ-010 template versions; fix the own-part default-value limit; the two proposed wiki tasks). Then: milestone-3 test, TSK-164 version 0.7.0, librarian maintenance + release review, final test, RC (list the own-part default-value limit). Next: TSK-163 (web UI) after 162; then triage proposals (own-part-render-without-template-defaults, draft-show-content-escaping, shared-library-source-name, own-layer-word-shared, commit-id-rule-repeated, update-error-mapping-repeated, draft-held-file-comment; CLI wording "no longer managed" from PreviewFile::managed). Next: then 170, 162, 163; milestone-2 test; 164; final test. Owner open: §6.1 versioning, §6.3 application order (Leader replied with proposals). Written: TSK-166 (status, registry, update --all; referenced), TSK-168 (unapply every template; from 156 exception), TSK-167 (draft apply, full). Order: 156 → 166 ∥ 168 → 167 → 161 → 162 → 163 → 164. Milestone 1 test after 156, 166, 168 merge. Milestone-1 triage for the owner: held B-only file keeps B listed (TSK-155 review 1); proposals added-section-after-owners-last-line, taken-out-section-next-to-owners-edit; corrections: update↔unapply cycle and long functions (TSK-155 review 3–4), rename History::sorted. Next was: 156 (CLI, milestone 1 end), 160. Milestone-2 triage: TSK-157 draft leftovers, proposed/commit-id-rule-repeated.md, rename `History::sorted()`, joining.md own-entry line.
  Librarian gaps for later tasks: a page for the project's template list; glossary entries "list of templates", "draft".

- 2026-11-20 template work for migrating ctxm done (ai-directives REQ-008, cf926d0; library 57a6956): ctxm template
  for 0.7, coding tags wait for a tagging command, wiki settings as agents-metawork variables, new web-ui template;
  scratch-checked. Next (owner's go-ahead needed): ctxm's switch-over.
- 2026-11-20 owner "Yes, draft it": draft in `.ctxm/draft/` (uncommitted; library 907e900; 7 templates + own CLAUDE.md
  Project section + own .claude/rules/ctxm-project.md; wiki values set by hand in draft.toml, no CLI for it).
  Clean preview in reports/ctxm-draft-preview/. Switch-over not approved yet: remove old CLAUDE.md, old agents
  (worker, reviewer, tester, librarian), rules clean-code + verification, then `ctxm apply`; move this file to
  ctxm/main/progress.md. Open with owner: commit form, dependency approvals. Proposal for 0.8: proposed/draft-variable-values.md.

## Open with the owner
- 2026-11-19 the librarian moved 8 reviewer notes into the wiki; its `git rm agents/reviewer/*.md` was denied by the permission check. Owner to decide whether they may be deleted (Leader did not delete them on the agent's behalf). Also: two wiki housekeeping tasks proposed for 0.8 (proposed/wiki-split-limit-pages-0-8.md, wiki-browser-drivers-one-page.md).
- 2026-11-19 own-part render limit: owner "Keep for 0.7" — list it in the RC record's known limits; fix in 0.8.
- 2026-11-18 REQ-010 (template versions in git tags) APPROVED for 0.8 ("Approve as recommended"); plan it after 0.7 is released.
- 2026-11-18 REQ-009 §2a.4 "`ctxm update <template>` only that one" vs one library commit per project (a shared layer such as coding cannot be at two versions). Leader recommends: one commit per project, `ctxm update` updates every template; drop `update <template>`. TSK-153 written for update-all only.
- 2026-11-18 REQ-009 drafted (several templates per project; a viewable draft before apply), release 0.7. Waiting
  for approval; the owner decided §2.3 (.ctxm/), §2.4 (CLI for agents + web UI + --out) and §2.5 (project's own layer)
  on 2026-11-18. After it, in the
  owner's own projects: clean up the agent templates and migrate projects (sling-defender first, after its v0.11.0).

## Lessons
- 2026-11-19: scoping slips this release (TSK-152, 154, 157, 162, 163, 166): when a task adds a variant, a field or a screen kind, list every file that matches on it (grep the type name) before dispatch; ask the librarian to check scopes against the tree in the references batch.- 2026-11-19: testers keep skipping Must read pages when the brief lists only paths; in the tester prompt, name the 1–2 pages and the section to read, and say to open them.- Any task that runs a Chrome driver: put wiki/pages/web-ui/checks/browser-drivers-0-6.md in its Must read (TSK-140 lost ~10 min without it). Tell browser-running agents: stop own processes by PID, short TMPDIR.
- Never give the tester a task file path with a Log (reviewer findings): extract fields into a scratchpad brief.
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
- In flight (2026-11-27, later): W2 merged (b949ace5), `v0.8-url-upgrade` merged (be7dfc92, 1 round; inspector nit
  logged in decisions-0.8 point 4), AD-B3 merged in the library (8b5bf1f, 3 inspector rounds; r3 nits proposal
  `compare-r3-nits`). W2's gaps decided (decisions-0.8.md). Milestone 2/3 task folders deleted.
  Running, worktrees from 0a219ab9: `v0.8-W2-docs-followups` (problem-solver; submitted 7211ef52; r1 reviewer PASS, inspector 1 blocking (toolchain/updating.md:16 old rule) + 4 nits; fix round 1 running), `v0.8-archive-hidden-characters`
  (problem-solver, Q-O15; submitted d7d386b3; r1 reviewer PASS, inspector 1 blocking (tmp-task scratch in the main checkout) + 1 nit; fix round 1 running; its Docs line, the archive folders in the
  hidden-character check's places, goes to the next maintenance batch), `REQ-010-4A-version-pins` (foundation-worker, Opus), each round 1.
  Next: when a slot frees, the AD items (Q-O12 counted calls; Q-O13 task-form rule with `collector-tool-line`) via
  planner, then AD-B5, AD-T-B; sort the group's proposals (113 files) at group end; Q-O10 after 4A; 4B after 4A.
- 2026-11-27 later: replan `v0.8-replan-m3-end` saved in the plan (addendum at its end). `v0.8-W2-docs-followups`
  fix r1 4d735c5c, inspector r2 running (reviewer passed r1). `AD-REQ-009-A10-counted-calls` (foundation-worker, Opus,
  library worktree from 8b5bf1f) running. Next free slot: AD-A12 (standard-worker, agents-base text), then the
  addendum's waves (4M after 4A, 4B ...). (b) proposals: main decides in one pass before the RC.
- 2026-11-27 later: `v0.8-W2-docs-followups` merged (e8560d0a, 2 rounds; r2 nit proposal `setup-setpriv-sentence`
  for W3). `v0.8-archive-hidden-characters` fix r1 b363d88c, inspector r2 running (reviewer passed r1); after its
  merge run main's check with `agents/*/tmp-task/` present (its proposal). Running: 4A, AD-A10, AD-A12 (standard-worker,
  library worktree from 8b5bf1f).
- 2026-11-27 later: `v0.8-archive-hidden-characters` merged (78eaa326, 2 rounds; main's check passed with the real
  `agents/*/tmp-task/` present; r2 nit proposal `hidden-characters-prune-dirs-only`). AD-A12 submitted 54d5d00,
  AD-A13 reviewer running. Next: on AD-A12's merge start 5T (wave 16); AD-B5 after AD-A10 and AD-A12.
- 2026-11-27 later: AD-A12 merged in the library (b4890a6, 1 round, reviewer PASS). 5T started
  (`REQ-012-5T-browser-drivers-look`, foundation-worker on Opus, from ede88081). Running: 4A, AD-A10, 5T.
  AD-B5 (main) after AD-A10 merges.
- 2026-11-27 later: 4A submitted (2dbb781a + d7243cf6, lock format 8); its decisions ruled in decisions-0.8.md;
  inspector (Opus, with caselist) ∥ reviewer r1 running. Free slot left empty: no crate item until 4A merges, AD-B7
  waits for AD-A10, 5S for 5T. Running workers: AD-A10, 5T.
- 2026-11-27 later: 4A merged (ea92c38a, 1 round; nits placed in the plan; T-4 caselist saved). Q-O10 and Q-M6
  decided. 4B started (foundation-worker, Opus, from 113f7946). Running: AD-A10, 5T, 4B (3 workers). Next free slot:
  4M (e2e helpers), then AD-B7 after AD-A10, 5S after 5T.
- 2026-11-27 later: AD-A10 submitted (f10ce94), decisions ruled; AD-A11 inspector (Opus, caselist) ∥ reviewer r1
  running. 4M started (standard-worker, from 975fa34a). Running workers: 5T, 4B, 4M.
- 2026-11-27 later: AD-A10 merged in the library (99828bc, 1 round; nits and size cap to AD-B7). AD-B5 (real store)
  and AD-C3 wait for the owner's review of the collector at the RC (decisions-0.8). AD-T-B running (release-tester,
  throwaway store from 99828bc). Running workers: 5T, 4B, 4M. Next free slot: AD-B7, then 5S after 5T.
- 2026-11-27 later: 4M submitted (2afdeb66), inspector ∥ reviewer r1 running. AD-B7 started (standard-worker,
  library worktree from 99828bc). Running workers: 5T, 4B, AD-B7; AD-T-B testing.
- 2026-11-27 later: 4M r1: inspector 2 blocking + 9 nits, reviewer PASS (1 nit); fix round 1 (problem-solver)
  running. Four writers (slot slip, decisions-0.8): start nothing new until two finish.
- 2026-11-28 07:41: the previous session ended mid-work; resumed 5T, 4B, AD-B7, AD-T-B and the 4M r2 inspector by
  SendMessage (worktrees checked: 5T uncommitted, 4B f2c8a888 + uncommitted, AD-B7 staged, 4M 2930747c). Opus for
  inspector and foundation-worker until 18:00 today, then the files' models (tell the owner).
- 2026-11-28: 4M merged (2a8c28ae, 2 rounds). AD-T-B done: all acceptance passed, 2 defects → fix item
  `AD-REQ-009-TB-fixes` (problem-solver, library) after AD-B7 merges. 4B submitted (b5994be2), inspector (caselist) ∥
  reviewer r1 running. Writers in flight: 5T, AD-B7 (4B's slot held until it merges).
- 2026-11-28: 5T submitted (b684e805), inspector ∥ reviewer r1 running. Writers: AD-B7; 4B and 5T in review (slots held). /tmp/ctxm-browser-* count 31 (owner's 30 of 11-22 intact).
- 2026-11-28: 5T merged (3b07ce9e, 1 round; nits to 5S). 5S started (standard-worker, from 3b07ce9e). Writers: 4B fix r1 (problem-solver), AD-B7, 5S.
- 2026-11-28: AD-B7 submitted (814455e), AD-B8 inspector ∥ reviewer running (slot held). Writers: 4B fix r1, 5S.
- 2026-11-28: 4B merged (d23afe60, 3 rounds; remedy rule decided by main). 4C started (standard-worker, from d23afe60). In review: 5S r1, AD-B7 fix r1 (inspector r2). Writers: 4C, plus slots held by 5S and AD-B7.
- 2026-11-28: AD-B7 merged in the library (b346859, 2 rounds). 5S fix r1 running (nits 1-2 required). AD-REQ-009-TB-fixes started (problem-solver, library, from b346859). Writers: 4C, 5S fix, TB-fixes. Next: AD-A8 after TB-fixes (same area); 5A beside 4C when a slot frees.
- 2026-11-28 08:52: 5S merged (3ecdb8a9, 2 rounds; r2 nits proposal 5s-r2-nits). 4C fix r1 running (problem-solver, Opus). 5U started (standard-worker, from 3ecdb8a9). Writers: 4C fix, TB-fixes, 5U. 5A waits for 4C (both touch openapi.yaml).
- 2026-11-28: 4C fix r1 ff4c2d0f (contract 0.7.0), inspector r2 running. T-B fixes fix r1 ec29e8e, inspector r2 running. 5U running.
- 2026-11-28 09:20: 4C merged (479965b8), 5U merged (f16247eb), T-B fixes merged in the library (c44bbf6). Started from f16247eb / library c44bbf6: 4D (standard-worker), 5A (foundation-worker, Opus), AD-A8 (standard-worker, library). Queued: 4E after 4D's crate? (cli), v0.8-docs-files-followups before the final test, AD-T-C retest of T-B defects. Opus rule ends 18:00 today.
- 2026-11-28: 4D submitted (3643e937; started draft keeps every pin, two test changes ruled), inspector ∥ reviewer r1. AD-A8 fix r1 running (2 blocking: fail closed on unknown lock lines; version grammar = Version::parse). 5A running. Slots: 5A, AD-A8 fix, 4D (held).
- Lesson (2026-11-28): a reviewer's probe ran `git add -A` where its scratch folder was not yet a repository and committed in the main checkout. In every probe brief: create and `git init` the scratch folder first, and never run git in the main checkout.
- 2026-11-28: 5A merged (270227db, 1 round; nits to 4J/5B). 4E started (standard-worker, from 270227db). AD-A8 fix r1 1a43d1f, inspector r2 running (asked whether ctxm's lock writer can emit a line the allowlist refuses). 4D fix r1 running. Next: 5B after 4D (it takes 4D's server jobs).
- 2026-11-28 10:10: 4D merged (63844fb5, 2 rounds). 5B started (standard-worker, from 63844fb5; carries 4D's and 5A's server jobs). Running: 4E, 5B, AD-A8 fix r2 (last round). Next: 4F after 4E (cli), 4G (core) when a slot frees.
- 2026-11-28 10:25: 4E inspection r1: 2 blocking (ruled), reviewer PASS; 4E fix r1 running. AD-A8 fix r2 done (05b8c91); inspector r3 (last) running. 5B running (told: no `downgrade` in the web Mark). Writers: 4E fix, 5B, AD-A8 (in review). Next: merge 4E then 4F; merge AD-A8 in the library if r3 leaves nothing blocking. Opus rule ends 18:00.
- 2026-11-28 10:45: AD-A8 merged in the library (b6a9e6c, 3 rounds); its 4 r3 nits are item AD-REQ-009-A8-followups (problem-solver, library, from b6a9e6c), before AD-T-C. 5B submitted (0942d03a); inspector ∥ reviewer r1. 4E fix r1 running. Writers: 4E fix, 5B (in review), A8-followups. Next: merge 4E then 4F; 5B per its reports.
- 2026-11-28 10:55: 4E fix r1 done (1fb66bdc); inspector r2 running. 5B inspector ∥ reviewer r1 running. A8-followups running (library). Writers: 4E, 5B, A8-followups (all held). Next: merge 4E then 4F.
- 2026-11-28 11:15: 4E merged (40190dbe, 2 rounds; nits to 4F). 4F started (standard-worker, from e84c2c00, branch REQ-010-4F-cli-apply-draft). 5B fix r1 running (reviewer FAIL + inspector 2 blocking; ruled). A8-followups running (library). Writers: 4F, 5B fix, A8-followups. Next: 4G (core) when a slot frees; 5B r2 reviewer + inspector on the fix. Opus rule ends 18:00.
- 2026-11-28 11:45: A8-followups merged in the library (467bd66). 4G started (standard-worker, branch REQ-010-4G-project-status-core, leaves words.rs until 5B merges). Writers: 4F, 5B fix, 4G.
- 2026-11-28 12:20: 4F stopped (259 e2e tests fail: fixtures apply unreleased templates); ruled option 1 inside 4F (shared helper with --commit at head, setup only), resumed. 4G resumed with scope widened for clashes_listed. 5B fix r1 done (570b5ca7); inspector ∥ reviewer r2. Writers: 4F, 4G, 5B.
- 2026-11-28 12:45: 5B merged (22f8b1ac, 2 rounds). 4G told to merge main and add its words, plus 5B's r2 nit. Writers: 4F, 4G; one slot free.
- 2026-11-28 13:30: 4F submitted (6d9c3739); inspector ∥ reviewer r1. 4G running (told 5B merged). One slot free (next items wait on 4F/4G).
- 2026-11-28 13:50: 4G submitted (1b04b1f8); inspector ∥ reviewer r1. 4F inspector ∥ reviewer r1 running. Next: merge 4F/4G; then 4H (cli, after both) and 4J (core, after 4G).
- 2026-11-28 14:10: 4G r1: reviewer PASS, inspector 1 blocking (remedy never named at a project's pins) + 10 nits; fix r1 running. 4F reviewer PASS, inspector r1 running. 4J gains the one-Listed-builder note.
- 2026-11-28 14:30: 4F r1: reviewer PASS, inspector 3 blocking + 14 nits; fix r1 running (nits 13-14 to 4J). 4G fix r1 running. Writers: 4F fix, 4G fix; one slot free (4H waits on both, 4J on 4G).
- 2026-11-28 16:42: session resumed; 4G fix r1 (158e3fd4 committed) and 4F fix r1 (uncommitted edits) resumed. Opus rule ends 18:00: inspector and foundation-worker back to their files' models after.
- 2026-11-28 17:05: 4G merged (a2f80c45, 2 rounds; nits to 4J). 4J next (core, after 4G). 4F fix r1 running.
- 2026-11-28 17:10: 4J started (standard-worker, branch REQ-010-4J-core-tidy; core parts first, cli/e2e/docs after 4F merges). Writers: 4F fix, 4J.
- 2026-11-28 17:15: 4F merged (e5a8ca45, 2 rounds; nits to 4L). 4J told 4F merged. 4H starts (cli, after 4F+4G). Writers: 4J, 4H.
- Correction: the 17:05/17:10/17:15 times above were written ahead of the clock; 4G merged about 16:45, 4F about 17:00 (real time). 4H started 17:01 (standard-worker, from 180252f5).
- 2026-11-28 17:16: 4H submitted (4b20ec39); inspector (Opus, before 18:00) ∥ reviewer r1. 4J running (told 4F merged).
- 17:20: 4H r1: reviewer PASS, inspector 3 blocking + 11 nits; fix r1 running. Planner replan running (REQ-010 d: clash warning in plan reviews has no item). 4J finishing (2C core notes, wiki, full check).
- 17:31: 4J r1: reviewer PASS, inspector 2 blocking + 15 nits; fix r1 running. 4H fix r1 done (3f0f9c91), inspector r2 running. Replan added 4P/4Q/4R/5V. Opus rule ends 18:00.
- 17:35: 4H merged (c3237105, 2 rounds). 4L starts (cli, after 4H and 4M). Writers: 4J fix, 4L.
- 17:53: 4J fix r1 done (6c12cfaa); inspector r2 (last Opus dispatch, started before 18:00). From 18:00: inspector and foundation-worker on their files' models (no model override); tell the owner. 4L running.
- 17:53: 4L submitted (040f1ade); inspector (Opus, before 18:00) ∥ reviewer r1. 4J inspector r2 running. Next: merge 4J → 4P; merge 4L. From 18:00 no Opus override.
- 17:59: 4J merged (8adfebef, 2 rounds; nits to 4P). 4P starts (core, after 4J). Writers: 4P, 4L (in review).
- 18:00: Opus rule ended. Inspector and foundation-worker run on their files' models from now (no model override). Owner told. 4L fix r1 running (4 blocking ruled); 4P running.
- 18:14: 4L fix r1 done (9b2529f8, main merged); inspector r2 (Fable, the file's model). 4P running.
- 18:20: 4L merged (dc5a79f8, 2 rounds; nits and two boundary defects to 4Q). 4P reviewer PASS, inspector r1 running. Next after 4P: 4Q (cli, after 4P and 4L) ∥ 4R (server, after 4P).
- 18:25: 4P r1: reviewer PASS, inspector 1 blocking (wiki note) + 12 nits; fix r1 running. Only writer now: 4P fix. 4Q/4R wait for 4P.
- 18:42: 4P merged (37c4a2b5, 2 rounds). 4Q (standard-worker, cli) and 4R (foundation-worker, server/contract/web client, boundary yes) start from main.
- 19:03: 4Q submitted (451bf126); inspector ∥ reviewer r1. 4R running.
- 19:11: 4Q r1: reviewer PASS, inspector 2 blocking + 13 nits; fix r1 running (two proposals taken in). 4R submitted (c81926d6), four points ruled; inspector ∥ reviewer r1.
- 19:18: 4R r1: reviewer PASS, inspector 1 blocking (README contradiction) + 8 nits; merge held; fix r1 running (finding 1, nits 2-3; rest to 4K). 4Q told to leave line 28 until 4R merges. 4Q fix r1 running.
- 19:26: 4R merged (33844cb4, 2 rounds). 5V (standard-worker, web) and v0.8-query-fields-refused (problem-solver, server) start. 4Q fix r1 running; told to merge main and rewrite line 28.
- 19:43: 4Q merged (0f2a6bde, 2 rounds). v0.8-cli-followups starts (problem-solver, cli). Writers: 5V (in review), query-fields, cli-followups. 4K waits for query-fields (server) and cli-followups? no: 4K is core/library-git/server + tests/e2e/src; starts after query-fields merges.
- 19:45: 5V r1: reviewer PASS, inspector 1 blocking (types.ts 201) + 7 nits; fix r1 running (shared warning note with 3:1 bar taken in). cli-followups and query-fields running.
- 22:21: usage limit hit 21:xx (reset 21:40); resumed: 5V inspector r2, cli-followups (8d72d71f committed). query-fields f5d88ff9 submitted: inspector ∥ reviewer r1. Remaining axum query wording goes to 4K.
- 22:25: 5V merged (a7c95d3c). query-fields reviewer PASS, inspector running. cli-followups: --yes echo bound taken in before review.
- 22:30: query-fields merged (a6096226). 5V merged (a7c95d3c). cli-followups (13d1b39d) inspector ∥ reviewer r1. 4K started (standard-worker; waits on cli-followups for two_versions.rs and crates/cli). Next after: 4N (core, after 4K), then T-4, T-5, docs follow-ups, W3, AD-T-C, 6A, final test, RC.
- 22:40: cli-followups merged (5e580fe0, 1 round; reviewer PASS, inspector 0 blocking + 9 nits → proposal `cli-followups-r1-nits`; proposals `replacement-remove-only-own-staged`, `config-link-bound-test`, `config-library-docs-section`; cases 45-63 in `ctxm/tmp/v0.8-T-4/caselist-cli-followups.md`; Docs lines in `ctxm/tmp/v0.8-cli-followups/docs-lines.md` for W3). 4Ka told crates/cli and two_versions.rs are free. In flight: 4Ka only. Next: 4Ka review, then 4Kb, 4Kc, 4N.
- 23:12: 4Ka submitted (72f4eac7); inspector ∥ reviewer r1 (round 1). Rulings: 4Kd added (refusals name the template), lock-pin follow-up to the owner at RC. Next: 4Kb and 4Kc after 4Ka merges, then 4Kd, 4N.
- 23:15: 4Ka review r1 PASS (no defects; check 87 s at the default budget); inspector r1 running.
- 23:40: 4Ka merged (e5046bb3). Started 4Kb (worktree ../context-manager-wt/REQ-010-4Kb-server-followups) ∥ 4N (../context-manager-wt/REQ-010-4N-library-read-nits), both from e5046bb3. Queue: 4Kc after 4Kb; 4Kd after 4Kb and 4N; then T-4 ∥ T-5, docs follow-ups, W3, AD-T-C, 6A, final test, RC.
- 2026-11-29 08:52: session restarted; 4Kb and 4N had stopped with uncommitted work in their worktrees; both resumed (round 1, no submission yet).
- 09:07: 4Kb submitted (c67be1ce); inspector ∥ reviewer r1. 4N running.
- 09:12: 4Kb review r1 PASS (no defects); inspector r1 running; the known code-field compare waits for the fix round.
- 09:14: 4Kb r1: inspector 3 blocking; fix r1 (problem-solver) running, round 1 of 3. 4N running.
- 09:15: 4N submitted (5124f477); inspector ∥ reviewer r1. 4Kb fix r1 running.
- 09:19: 4N review r1 PASS (no defects; the 0.6 identifier claim is false since before 4N: proposal unapply-identifier-0-6-claim). Inspector r1 running. 4Kb fix r1 running.
- 09:23: 4N r1: inspector 2 blocking; fix r1 (problem-solver) running, round 1 of 3. 4Kb fix r1 running.
- 09:31: 4Kb fix r1 done (a97efeac); inspector r2 running. 4N fix r1 running.
- 09:39: 4Kb merged (677ef808). 4Kc started (standard-worker, ../context-manager-wt/REQ-010-4Kc-e2e-fixtures from 677ef808). 4N fix r1 running. Then 4Kd after 4N, then T-4 ∥ T-5.
- 09:43: 4N fix r1 done (2462791e); inspector r2 running. 4Kc running.
- 09:51: 4N merged (24b50e74). In flight: 4Kc only. Next: 4Kd after 4Kc; then docs-files-followups; T-4 ∥ T-5 after 4Kd.
- 09:52: T-5 running (release-tester, c7b68b6a). 4Kc running.
- 09:54: 4Kc submitted (fbaf76d8); inspector ∥ reviewer r1. T-5 running.
- 10:01: 4Kc review r1 PASS (no defects; proposal env-leak-test-diff-path); inspector r1 running. T-5 running.
- 10:02: 4Kc r1: inspector 1 blocking; fix r1 (problem-solver) running, round 1 of 3. T-5 running.
- 10:03: T-5 FAILED (D1-D3); fix item v0.8-T5-defects started (problem-solver, ../context-manager-wt/v0.8-T5-defects). 4Kc fix r1 running.
- 10:20: 4Kc fix r1 done (3cdf29ba); inspector r2 running. v0.8-T5-defects running.
- 10:27: 4Kc r2: inspector 1 blocking; fix r2 running (round 2 of 3). v0.8-T5-defects running.
- 10:28: v0.8-T5-defects submitted (9edec051); inspector ∥ reviewer r1. 4Kc fix r2 running.
- 10:33: T5-defects review r1 PASS (all 8 drivers ok; D2/D3 seeded break fails the new driver); inspector r1 running. 4Kc fix r2 running.
- 10:35: T5-defects r1: inspector 1 blocking (known); fix r1 running (round 1 of 3). 4Kc fix r2 running.
- 10:39: 4Kc fix r2 done (f33e1f49); inspector r3 running (round 3 of 3). T5-defects fix r1 running.
- 10:45: 4Kc merged (8f975119). 4Kd started (standard-worker, ../context-manager-wt/REQ-010-4Kd-pin-refusals-name-template from 8f975119). T5-defects fix r1 running. Then docs-files-followups; T-4 after 4Kd.
- 10:47: T5-defects fix r1 done (3a1a4021); inspector r2 running. 4Kd running.
- 10:54: T5-defects r2: inspector 1 blocking; fix r2 running (round 2 of 3). 4Kd running.
- 10:55: 4Kd submitted (96ae13b8); inspector ∥ reviewer r1. T5-defects fix r2 running.
- 11:00: 4Kd review r1 PASS (no defects); inspector r1 running. T5-defects fix r2 running.
- 11:01: 4Kd r1: inspector 1 blocking; fix r1 running (round 1 of 3). T5-defects fix r2 running.
- 11:02: T5-defects fix r2 done (8fbdbead); inspector r3 running (round 3 of 3). 4Kd fix r1 running.
- 11:10: T5-defects merged (597f749d). In flight: 4Kd fix r1. Next: 4Kd, then docs-files-followups ∥ T-4 (after 4Kd).
- 11:27: 4Kd fix r1 done (8aa1426f); inspector r2 running.
- 11:37: 4Kd merged (62d3ccfa). T-4 started (release-tester, 62d3ccfa). docs-files-followups started (problem-solver, ../context-manager-wt/v0.8-docs-files-followups). Then W3 after T-4, AD-T-C, 6A, final test, RC.
- 11:46: T-4 PASSED (62d3ccfa). AD-C6/AD-T-C wait for the owner's review at the RC (AD-B5 ruling). Running: docs-files-followups. Next: W3, 6A, final test, RC.
- 11:51: docs-files-followups submitted (c2b2cd2c); inspector ∥ reviewer r1.
- 11:54: docs follow-ups review r1 PASS; inspector r1 running.
- 13:50: docs follow-ups r1: inspector 0 blocking, 9 nits; fix r1 on the same branch (round 1 of 3) before the merge.
- 14:03: docs follow-ups fix r1 done (dd5fd573); inspector r2 running.
- 14:11: docs follow-ups merged (7be6ae7b). W3 running (librarian). Next: delete the group's task folders, sort proposals, 6A, final test, RC.
- 14:36: W3 done (f69bceac). Group task folders deleted. Next: sort the proposals, 6A, final test, RC.
- 14:37: 6A running; proposals being sorted (read-only). Next: final test after 6A, RC.
- 14:42: proposals sorted; 32 deleted. v0.8-pre-rc-fixes started (problem-solver). 6A running. Next: final test after both, RC.
- 14:43: 6A submitted (07c7cf7f); reviewer r1 running (inspector skipped: data values, per the plan). Pre-RC fixes running.
- 14:50: 6A merged (32f1dcd5). Pre-RC fixes running. Next: final test after it, RC.
- 14:54: pre-RC fixes submitted; inspector ∥ reviewer r1.
- 14:58: pre-RC fixes review r1 PASS; inspector r1 running.
- 14:59: pre-RC fixes r1: 0 blocking, 7 nits; fix r1 on the same branch before the merge.
- 15:09: pre-RC fixes fix r1 done (d8cfdfcc); inspector r2 running.
- 15:16: pre-RC fixes merged (b1df11e9). Final test running (release-tester). Next: RC v0.8.0-rc.1 and its record.
- 15:28: final test PASSED. Writing the RC record; then tag v0.8.0-rc.1.
- 15:43: RC v0.8.0-rc.1 tagged with its record `ctxm/releases/v0.8.0-rc.1.md`. Waiting on the owner: the RC decision and section 5 of the record (questions, own steps: collector review, ADR-023, update-advisories). After it: approve → tag v0.8.0; changes → fix items, rc.2; the 97 class A cleanups to the planner.
- 15:54: owner asked for CLI examples with output (RC rc.1 changes). v0.8-doc-examples started; then rc.2.
- 16:06: doc examples review r1 PASS; inspector r1 running; readable rc.2 record being written.
- 16:28: doc examples merged (cfff39b0). RC v0.8.0-rc.2 tagged with the readable record. Waiting on the owner: the RC decision and the record's Decide section.
- 16:40: owner approved rc.2 ("Approve, tag v0.8.0"). v0.8.0 tagged on 25dd8653 and pushed. 0.8 RELEASED. Next: the 97 class A cleanups to the planner; open with the owner: Decide questions 5, 7, 8, 9, 12, the collector review, ADR-023, update-advisories, the install.
- 16:50: owner "yes, let's do them and in the meantime let's install the new version". Install running (scripts/install.sh); planner v0.8-cleanups-plan running on the 97 class A rows. Next: save the plan in ctxm/plans/, ask the owner which release (delegation ended with 0.8), run it.
- 16:55: ctxm 0.8.0 installed in ~/.local/bin (was 0.7.0); ctxm status runs on this project.
- 16:58: FOUND: the real ctxm config names a probe's library (ctxm/tmp/AD-REQ-009-A8-collector-0-8-lock/probe2/lib), so ctxm status here exits 1 (pinned commit 907e900 not held). A probe from AD-A8 wrote it (it broke the never-touch-the-real-config rule). Asked the owner to restore it; main changes no config.
- 17:10: owner asked to host the library in ~/projects/ctxm-templates and a private GitHub repo. Done: cloned from ~/.local/share/ctxm/library (907e900), pushed to github.com/adKoch/ctxm-templates (private), ctxm config library set to it; ctxm status exit 0. Proposal probe-wrote-real-config saved. Planner v0.8-cleanups-plan still running.
- 17:40: planner v0.8-cleanups-plan done: plan saved as ctxm/plans/v0.8-cleanups.md (51 rows planned in 7A-7J, 7K-7P, AD-F1-F3; 37 done; 6 not class A; 3 not plannable). Proposals delete-done-proposal-files, delete-0-8-task-folders, library-req-009-commit saved. Waits on the owner: which release (planner recommends 0.9 milestones 1-2, not 0.8.1). Nothing started.
- 17:50: owner chose "A 0.8.1 patch". Plan ctxm/plans/v0.8.1.md. Starting wave 1: REQ-010-7A-commit-pin-one-route, REQ-010-7C-git-store-test-nits, REQ-010-7G-web-stub-warning-bar (worktrees ../context-manager-wt/<task>, from main).
- 17:55: wave 1 running (7A, 7C, 7G). Note: the plan has no version item (0.8.0 → 0.8.1, as 6A was in 0.8); add one before the final test (planner, as a replan line).
- 18:20: 7C submitted (a86e794a, check ok). Inspector ∥ reviewer r1. 7A, 7G running.
- 18:22: 7H started (worktree from main 8d25cba5).
- 18:40: 7G submitted (0dbcda2f; check ok on 7a56e6de, check-wiki on the last). Inspector ∥ reviewer r1. Proposal stub-and-tests-page-split saved.
- 18:42: AD-F1 started (library worktree ../ai-directives-wt/AD-REQ-009-F1-collector-tidy from library main 467bd66).
- 18:50: 7C review r1 PASS (2 nits); waiting on its inspector.
- 18:58: 7A submitted (c538ca05). Inspector ∥ reviewer r1 (reviewer runs the v0.8.0 byte probe against ~/.local/bin/ctxm). 7L started.
- 19:00: 7G review r1 PASS (1 nit); waiting on its inspector. 7L worker started.
- 19:10: 7C inspection r1: 2 blocking, 2 nits, 4 Docs lines (ctxm/tmp/REQ-010-7C-git-store-test-nits/inspection-r1.md). Main: finding 2 stays blocking (the nit's purpose, not only the plan's first clause). Fix round 1 → problem-solver when a writer slot frees (7H, 7L, AD-F1 running).
- 19:15: 7G inspection r1: 1 blocking, 13 nits, 2 Docs, 4 proposals (saved: warning-note-hook-drop, stub-shared-415-accessor, t1-look-conflict-screen [main: goes into T-1's brief], withheld-note-one-wording [owner]). Fix round 1 queued for problem-solver (after 7C's).
- 19:25: 7A review r1 PASS (probe: 110 commands, 440 files identical to v0.8.0; 1 nit). Waiting on its inspector.
- 19:35: 7A inspection r1: 2 blocking (1: the v0.8.0 probe missing from the submission — the reviewer's probe in the task folder exists, the inspector did not see it; 2: a new store↔commit_pin mutual import), 6 nits, 3 Docs, 3 proposals saved. Fix round 1 queued (3 queued: 7C, 7G, 7A).
- 19:45: 7H submitted (c9277ad3, 640 tests before/after). Inspector ∥ reviewer r1. 7C fix round 1 → problem-solver (round 2 of 3 next). Queued: 7G fix, 7A fix.
- 19:55: AD-F1 submitted (library cd52060; collector code-running files changed: add to the owner's collector review). Inspector ∥ reviewer r1. 7G fix round 1 → problem-solver. Queued: 7A fix.
- 20:05: 7H review r1 PASS (638 test names identical; 1 nit). Waiting on its inspector.
- 20:15: 7H MERGED (6da01deb; main check 164 s ok, audit 0 vulns; pushed; worktree and branch removed). 7J unblocked (carries 7H's nits 1,3,6,7 and 2 Docs). AD-F1 r1: reviewer PASS, inspector 1 blocking + 8 nits; fix round queued; code-running, not published before the owner's review. Queue for slots: 7A fix, AD-F1 fix, 7J.
- 20:30: 7G fix r1 done (8d67a123; nit 12 refused by the permission system, left as it is). Inspector r2 on the fix. 7A fix round 1 → problem-solver. Queue: AD-F1 fix, 7J.
- 20:45: 7C fix r1 done (139f0af3). Inspector r2 on the fix. AD-F1 fix round 1 → problem-solver. Proposal packed-refs-reported-once (possible defect, owner). Queue: 7J.
- 21:00: 7G MERGED (84134eed), 7C MERGED (84318a98); main check ok (166 s, 125 s), audit 0; pushed; worktrees removed. 7L submitted (7e8f07e6); inspector ∥ reviewer r1; 3 proposals. Note: plan read: lines 'wiki/pages/development/scripts.md' now mean development/scripts/README.md; rows go to when-to-run.md. 7J started from main.
- 21:10: 7L review r1 PASS (no findings). Waiting on its inspector.
- 21:20: 7A fix r1 done (81d092ad; probes 110 + 472 runs identical to 0.8.0). Inspector r2 on the fix. Proposals draft-pin-refusal-cut (possible defect, owner), server-probes-no-curl. 7N started from main.
- 21:35: AD-F1 fix r1 done (library 6be8074). Inspector r2 on the fix. AD-F2 started (library worktree from 467bd66).
- 21:55: 7L MERGED (cf71ae4d), 7A MERGED (aa5db216); main check ok (107 s, 163 s), audit 0; pushed; cleaned. AD-F1 MERGED in the library (8d0e04a; library check ok; pushed; NOT published to the store — code-running, waits on the owner's collector review). 7J review PASS, waiting on inspector. 7B started. Next free slots: 7F, 7K, AD-F3 (after AD-F2).
- 22:05: AD-F2 submitted (library 6a8439b; guard probe identical). Inspector ∥ reviewer r1. FOUND: the ctxm guard lets '..' paths through (proposal guard-dot-dot-paths) — raised to the owner. 7F started.
- 22:10: 7N submitted (cf3d4b8d). Inspector ∥ reviewer r1. 7K started (carries 7L's nits 2, 6, 13 and Docs lines). Asked the owner about the guard '..' gap.
- 22:20: 7J inspection r1: 1 blocking (the guard's assert runs inside git2's Odb::foreach closure, whose panic is caught and not raised), 9 nits, 4 Docs, 1 proposal. Reviewer PASS. Fix round 1 queued (slots: 7B, 7F, 7K).
- 22:30: AD-F2 inspection r1: 1 blocking (the new draft-showing doc relies on exported shell state an agent's shell drops, so step 5 could run in the real project), 9 nits, 3 Docs, 4 proposals. Fix round queued after 7J's (slots: 7B, 7F, 7K).
- 22:40: 7N inspection r1: 2 blocking (1: a fact trimmed from boundary.md; 2: main's decision — link case pinned, plan line corrected), 9 nits, 4 Docs, proposals. Workspace copied from the worktree to the main checkout. Fix round queued after 7J, AD-F2.
- 22:45: AD-F2 review r1 PASS (no findings; library check 203 s, once 269 s of 300 s under load from parallel checks — watch the budget). Fix round for the inspector's blocking finding still queued.
- 22:50: 7N review r1 PASS (browser check 8 drivers ok; probe ok). Fix round for the inspector's 2 blocking still queued.
- 22:55: 7F submitted (ff45df67; probe 280 replies same as 0.8.0; its check took 293 s of 300 s under parallel load). Inspector ∥ reviewer r1. 7J fix round 1 → problem-solver. Queue: AD-F2 fix, 7N fix. Watch: check times near budget with 3 workers + reviewers running checks at once.
- 23:05: 7B submitted (9db7700b; probe identical; touched crates/server/tests/contract/versions.rs for the Deref removal). Inspector ∥ reviewer r1. AD-F2 fix round 1 → problem-solver. Queue: 7N fix. Writers: 7K, 7J fix, AD-F2 fix.
- 2026-11-30 08:19: owner "Not now" on the guard '..' gap (recorded). 7F review r1 FAIL (1 blocking: a missing required field beside a present optional or typed field is named 'cannot read' instead of 'missing', differs from 0.8.0). Usage limit stopped 6 agents mid-work (7B inspector, 7B reviewer, 7F inspector, 7K worker, 7J fix, AD-F2 fix): resume each with SendMessage once the limit resets (12:20 Europe/Warsaw). Then: 7F fix round, 7N fix round.
- 08:20: 7F inspection r1: 2 blocking (same defect as the reviewer: a value given beside a missing required field is read by a second reader with other rules; and no saved test or probe sends that case), 5 nits, 2 Docs. Fix round queued (after 7N's). Its fix includes the saved case.
- 08:22: 7B review r1 PASS (no findings; status/update can't reach first_cause_and_all_left). Waiting on its inspector.
- 08:26: 7B MERGED (42e97cbd; main check 141 s ok, audit 0; pushed; cleaned; its 5 Docs lines to the librarian after milestone 1). 7J fix r1 done (1a9fbf03, merged main in 15fa427f); inspector r2. 7N fix round 1 → problem-solver. Queue: 7F fix, 7D, 7E.
- 08:27: AD-F2 fix r1 done (library 007e520; guard byte-identical). Inspector r2. 7F fix round 1 → problem-solver. Queue: 7D, 7E. Writers: 7K, 7N fix, 7F fix.
- 08:31: 7J MERGED (33f19385; main check 122 s ok, audit 0; pushed; cleaned). Merged on main: 7A 7B 7C 7G 7H 7J 7L. Left in milestone 1: 7D, 7E (not started), 7F (fix round running). Writers: 7K, 7N fix, 7F fix.
- 08:32: AD-F2 inspection r2: 1 blocking (doc step 1's cp -r copies a symlinked store path as a link, so later steps write the real store), 10 nits. Fix round 2 queued = round 3 of 3 (the last before the owner). Queue: AD-F2 fix r2, 7D, 7E.
- 08:36: 7N fix r1 done (0cdde057; boundary.md split with a sibling page, fact restored). Inspector r2. Ruling on nit 5 logged. AD-F2 fix round 2 (round 3 of 3) → problem-solver. Queue: 7D, 7E.
- 08:37: 7K submitted (e95a2698, 1ffe3993); two rulings logged (first-run Nix download of 0.7.0's pinned inputs accepted, told to the owner). Inspector ∥ reviewer r1. 7D started.
- 08:38: 7F fix r1 done (7b540e55; probe 521 lines identical to 0.8.0). Inspector r2 ∥ reviewer r2. 7E started. Writers: 7D, AD-F2 fix r2, 7E.
- 08:40: 7K review r1 PASS (no findings; writes only under .cache, controls fail as they should). Waiting on its inspector.
- 08:45: 7N MERGED (5ffb5d9f, check 140 s), 7F MERGED (9bcda506, check 112 s); audit 0; pushed; cleaned. Milestone 1 left: 7D, 7E (running). Then T-1. Milestone 2: 7K (waiting on inspector), 7M, 7P. Library: AD-F2 fix r2 (last round) running, AD-F3 after.
- 08:46: 7E submitted (ce18fbfa; probe identical; removed one assertion and the --help/--version walk entries, per the item's 'or it goes'). Inspector ∥ reviewer r1. Writers: 7D, AD-F2 fix r2. 7M waits for 7K merge; AD-F3 for AD-F2.
- 08:48: AD-F2 fix r2 done (library 9a304d2; guard identical; symlinked-store probe on scratch only). Inspector r3 (last round; blocking → owner).
- 08:48: 7K inspection r1: 2 blocking (colour probe: arguments re-read as shell text by script(1) under the caller's SHELL and HOME; a copied CTXM_PROBE_HOME still names the real library and projects by absolute path), 15 nits, 7 Docs, 3 proposals. Fix round 1 → problem-solver now.
- 08:50: 7E review r1 PASS (no findings; 11 extra --help/--version lines identical to 0.8.0). Waiting on its inspector.
- 08:51: 7E inspection r1: 2 blocking (removing --help/--version from the walk changes hints after a passed-but-refused word, e.g. 'ctxm - --help show x'; the new doc sentences are untrue), 8 nits, 3 Docs. Reviewer PASS (its probe lines did not reach that case). Fix round 1 → problem-solver now.
- 08:56: AD-F2 MERGED in the library (f384393; library check 144 s ok; pushed; NOT published — the guard annotation is a code-running file; cleaned). AD-F3 started from library main f384393.
- 08:59: 7D came back partly done (3 cases); main decided within the plan (decisions log); sent back to finish.
- 09:00: 7E fix r1 done (44b89d0b; hint probe identical to 0.8.0). Inspector r2.
- 09:03: AD-F3 submitted (library 12823a0; 194 tests before and after). Inspector ∥ reviewer r1.
- 09:06: 7E MERGED (6d20ab1b; check 105 s ok, audit 0; pushed; cleaned). Milestone 1: only 7D left (finishing). Then T-1 (with 7Q caselists, 7A r2 cases 19-20, 7G look incl. ConflictScreen, 7E nit 4 on musl error wording, the release-uncommitted-edits case).
- 09:06: AD-F3 inspection r1: 0 blocking, 4 nits. Waiting on its reviewer.
- 09:11: AD-F3 MERGED in the library (cdb5da8; library check 123 s ok; pushed; cleaned). Library group done; AD-T-F release-tester started (synthetic only). 7D finished (round 2: 40078a73, d9f4138a; merged main 6ef87aba); inspector ∥ reviewer r1.
- 09:11: 7K fix r1 done (45e2005e, 4cb2eab4; CTXM_PROBE_HOME removed; hostile-argument probe plants nothing). Inspector r2.
- 09:14: 7D review r1 PASS (no findings; seeds fail as they should; output identical to 0.8.0). Waiting on its inspector.
- 09:22: 7D MERGED (9f230ce8, check 130 s), 7K MERGED (daa5b076, check 95 s); audit 0; pushed; cleaned. MILESTONE 1 merged (7A-7J). v0.8.1-T-1 release-tester started on daa5b076 (caselist ctxm/tmp/v0.8.1-T-1/caselist.md). 7M started (milestone 2). Library: AD-T-F running.

## 2026-11-30: commits in the real store not made by this session
- `~/projects/ctxm-templates` moved from 907e900 to aa98e73, already on origin: `1bcca7b AD-REQ-010: planner sizing` (08:23), `c3c72f3 Release ctxm@0.1.0` (09:07), then ten `Release <t>@0.1.0` commits and tags at 09:24:50.
- None of this session's agents ran those commands (their logs checked). The AD-T-F tester only read the store (`ls`, `git log`, `git status`) and worked on a copy. That breaks the never-touch-the-store rule, even though it only read.
- Waiting on the owner: did they (or another session) make them? Nothing in the store is changed until they answer.

## 2026-11-30: 7M submitted
- 7M (`REQ-012-7M-code-point-writer`, f22b1400) round 1: reviewer PASS; inspector 1 blocking + 13 nits (inspection-1.md). Finding 4 (refuse .git/.ctxm/managed files) goes to the owner; the rest fixed by problem-solver in 6609487b (fix-2.md; nit 12 not fixed, out of scope); inspection 2: nothing blocking (7 nits saved as proposal code-point-writer-round2-nits). MERGED 7db9f9d7, check ok, audit 0, pushed, worktree and branch removed. 7P started (worktree ../context-manager-wt/REQ-012-7P-wiki-checks), round 1. Submission in `ctxm/tmp/REQ-012-7M-code-point-writer/submission-1.md`.
- New proposal `split-script-tests-page`: script-tests.md is at 600 words. 7P also names a new test in `script-tests.sh`, so its brief must say this.
- Still running: v0.8.1-T-1. Still waiting on the owner: the commits in the real store.

## 2026-11-30: v0.8.1-T-1 done
- PASS as a regression against 0.8.0 (report `ctxm/tmp/v0.8.1-T-1/report.md`). Milestone 1 is done.
- D1, defect, pre-existing in 0.8.0: `template release` silently leaves uncommitted fragment edits out of the tag. A fix would change behaviour, so it goes to the owner (proposal `release-warns-uncommitted-fragments`).
- Mistakes in main's own caselist (not product defects): case 4's "stdout empty", and the `getDraftPreview` tail equal to `draft show`'s.
- Not tested, carried to T-2 or the final test: FragmentScreen, LocalDiffScreen and ConflictScreen warning bars in a real browser; case 17 and the config-library refusals on the musl build; a comparison against the 0.8.0 web build.
- Three `Docs:` lines saved for the librarian's maintenance batch (in the report).
- Pre-existing oddity: a lock pin that is not a commit id gives 500 on the server's project routes.
- 2026-11-30: 7P's worker was stopped when the session ended (no commits, clean worktree); resumed with SendMessage.
- 7P round 1 stopped at 8b59417f: check-wiki fails on four stale `covers:` entries. Main ruled (decisions-0.8.md) and sent the worker back to fix them.
- 7P submitted 79f6d46e (on 8b59417f), check ok. Round 1: reviewer PASS (review-1-report.md); inspector running.
- 2026-11-30: owner: the ctxm-templates commits and releases are theirs. Store question closed. Main's check: none of the owner's changes is a code-running file (AD-F1/F2 still unpublished). This project is on the 0.1.1 pins, and every managed file is unchanged. The owner's commits on main (6007b304, e22ebb5b, AD-REQ-010/011) touch none of 7P's files. CLAUDE.md now has the direct lane, and findings go back to the worker; main follows it from now on.
- 7P: inspection 1 had nothing blocking (12 nits saved as proposal wiki-checks-round1-nits, plus 2 proposals). MERGED a6e537b9, check ok, audit 0, pushed, worktree and branch removed. Milestone 2's items are all merged; T-2 next.
- AD-REQ-012 (ai-directives deprecated note): request drafted, direct lane; waits on owner approval. T-2 (v0.8.1-T-2) running on a6e537b9.
- v0.8.1-T-2 PASS, no defects (ctxm/tmp/v0.8.1-T-2/report.md). Milestone 2 done. Next: librarian maintenance (milestones 1+2), the version item, the final test.
- Running: v0.8.1-docs-maintenance (librarian, worktree ../context-manager-wt/v0.8.1-docs-maintenance) and v0.8.1-replan-version (planner, the 0.8.0→0.8.1 version item). AD-REQ-012 still waits on the owner.
- Planner replan `v0.8.1-replan-version` saved into the plan: item 7S (version 0.8.1, trivial, reviewer only), then `v0.8.1-final`, then RC. The contract stays 0.7.0, and there is no changelog. The 7S worker starts now.
- 7S submitted 2a88cbbe (check ok, --help probe identical). Reviewer running (trivial item: inspector skipped, per plan).
- AD-REQ-012 approved (direct lane); worker started, task AD-REQ-012-direct-deprecated-note, worktree ../ai-directives-wt/AD-REQ-012-direct-deprecated-note.
- 7S reviewer PASS; MERGED fe889379, check ok, audit 0, pushed, cleaned up. Plan's final-test text: 26 → 28 commands (7S review).
- Librarian maintenance merged fcf929b4 (6870e76f), check ok, pushed, cleaned up. Report: ctxm/tmp/v0.8.1-docs-maintenance/report.md; its gaps and owner questions go to the owner at the RC. Group task folders are kept until the RC record is written (proposals cite them).
- AD-REQ-012 submitted bb01faa (ai-directives); reviewer next.
- Final test v0.8.1-final on fcf929b4 next.
- AD-REQ-012: reviewer PASS; MERGED in ai-directives 503e985, library check ok, pushed, cleaned up. Done.
- 2026-11-30, recorded by another session (the owner's "Yes, record them"): AD-REQ-013, AD-REQ-014 and AD-REQ-015 were done directly in `~/projects/ctxm-templates` outside this project; their records are in `ctxm/requests/AD-REQ-013-first-releases-and-version-free-ctxm/`, `.../AD-REQ-014-inspector-own-model/`, `.../AD-REQ-015-lanes-group-inspection-planner-assumptions/`. Store: godot and game-code released, ctxm@0.2.0 without a version in its text, inspector on `model_inspector` (Opus), small/big item lanes with smallfixes, group inspection, planner assumptions and `unsure` log; agents-base@0.3.0 and the chain. The store is 23 commits ahead of origin, tags local: pushing waits on the owner. This project is not updated: still on release-planning@0.1.1, network-security@0.1.1 and the 0.1.1 domain templates.
- v0.8.1-final PASS on fcf929b4 (report ctxm/tmp/v0.8.1-final/report.md), F1 (warning bars look changed, owner's call) and F2 (browser-check flake, problem-solver diagnosing, no change to main).
- RC: tagged v0.8.1-rc.1 on fcf929b4, pushed; record ctxm/releases/v0.8.1-rc.1.md. Waits on the owner: F1, D1, the code-point writer's reach, librarian questions; then approve (tag v0.8.1) or rc.2.
- F2 diagnosed (problem-solver): git 2.54's automatic maintenance repacks the fixture library; ctxm not affected; 0.8.0 same. Fix ready, not applied (proposal browser-fixture-maintenance-off). RC record updated.
- Owner: F1 accepted ("Keep the new look"). Still open for the RC: D1, the F2 fix (rc.2 or 0.8.2), the code-point writer's reach; then approve or rc.2.
