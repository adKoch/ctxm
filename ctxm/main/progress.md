# main: resume point

## Now (2026-11-21): release 0.8, milestone 1
- ctxm runs on its templates (library commit 907e900). `records/` and `agents/` are the archive up to 0.7.0.
- Scope approved (owner "All those approved. Let's begin", 43cb7138): REQ-010, REQ-011, REQ-012, the correction
  `porcelain-kept-unmanaged`, librarian wiki batches (the six wiki proposals). Record:
  `ctxm/discussions/2026-11-20-migration-and-0-8.md`.
- Done: doc maps (2330bc1c, REQ-010 re-map ba76ce96); REQ-010 amendment 1 approved with f-l (850c2d3d); plan
  saved `ctxm/plans/v0.8.md` (19d8baf0). main decided D5 (no-change release exits 1), D8 (draft pins, `ctxm show`).
- W0 done (e3e4b6b2). Owner decided the plan ("Take suggestions", 45e4a180); behaviours in REQ-010, REQ-011.
- REPLANNED 2026-11-21 (owner "Let's do whole replanning…"): `ctxm/plans/v0.8.md` from run `v0.8-replan` (5ecc90f2),
  0.8 + AD-REQ-009 interleaved; dated chain 1I → AD-C1 → AD-A3 → AD-A5 → AD-D1 → AD-D3 (D3 by 2026-12-08, owner's go).
  Owner questions Q-O1..Q-O9 open (end of the plan); main answered Q-M1..Q-M5 in the plan.
  - `REQ-012-1I-flake-split` (boundary): reviewer PASS r1; inspector r1 1 blocking (direnv); round 2 fix 777c62b6 (.envrc watch_file, a code-running file); inspector re-reading.
  - `REQ-009-1L-kept-unmanaged-one-path`: reviewer PASS r1; inspector r1: 1 blocking (unapply review may say "no
    longer managed" for a held file: a REQ-009 defect). Round 2: problem-solver reproduces, then fixes.
- Merged in the library: `AD-REQ-009-A6-template-text` (ai-directives 051c1c7, pushed; AD-A7 PASS). The ctxm store
    gets these files only at AD-C3 (`ctxm update`).
    Library note: its REQ-009 request set is untracked in ai-directives main; not committed by this session.
- Merged: 1B (b8c31009, 2 rounds), 1A (00955f0a, 3 rounds), 1E (6574425c, 1 round), 1G follow-up (9f129fa7, 2
  rounds). `check.sh` has 7 steps (64 s on main).
- In flight (worktrees in `../context-manager-wt/<task>`, branch = task name), from 92f2950e:
- Merged: `REQ-012-1C-audit-script` (5208be70, 3 rounds): audit on main 0 vulnerabilities, exit 0.
    (owner: "Upgrade all three"), unsound warnings fail or not, an accepted-advisory list or not. r1 reviewer: 1
    blocking (no saved test). Inspector r1: 2 blocking (false-pass path; no saved test) + 8 nits, caselist for T-1 in ctxm/tmp/<task>/inspection-round-1.md. Round 2 fix 69b6ca94: reviewer PASS; inspector r2: audit.sh's own rules still untested (blocking, rule 13). Round 3 fix cff558bd (audit.sh rules tested on stand-ins; 62 node tests); inspector re-reading (last round).
- Merged: `REQ-012-1H-advisory-upgrades` (d3807840, 1 round): libz-sys 1.1.33, pulldown-cmark 0.13.6, happy-dom 21.0.4;
  0 known vulnerabilities (4 unsound warnings remain, owner open).
  - `REQ-012-1D-browser-drivers` (boundary): reviewer PASS r1; inspector r1 2 blocking + 16; round 2 fix 21025d3a (1 blocking left); round 3 fix 8bd19922; inspector r3 nothing blocking. Merge conflicts with main (docs/scripts.md, tests-and-tags.md): problem-solver merging main in. (was: raw hostile
    characters; a throwing stop skips the rest) + 16 nits, caselist in ctxm/tmp/<task>/. Round 2: problem-solver fixing.
- Owner told: today's locks have advisories (libz-sys, pulldown-cmark, happy-dom; unsound git2, rustix, tokio); 1C
  lists them formally, then they go to the owner as dependency items before the reviewer blocks on them.
- 2026-11-21 game migrations DONE: sling-defender 42af9aff, turn-defender 0d106026 on `main` (game-code, nix, own
  Project section; old setup in `agents/pre-templates/`; wiki in `ctxm/wiki/`, 800 words). Left for each game's own
  session (owner's call): its resume point `agents/leader/progress.md` → `ctxm/main/progress.md`, the librarian seed
  batch; turn-defender's untracked `.codex/`, `AGENTS.md`, `diff.out`, `agents/leader/for-0.9.md`; the full
  selective check (turn-defender's hit the 300 s budget; one e2e timing failure, `test_v05_pause_frame_timing`).
- Waits on the owner, blocks nothing: metrics for comparing template setups (proposal in
  `ctxm/discussions/2026-11-21-template-metrics.md`; owner "In the templates": draft request set
  ai-directives `main/requests/REQ-009-setup-metrics`; timing "With 0.8, back-fill"; APPROVED ("Approve"); map done; outline topic later with a new librarian version; planner
  `AD-REQ-009-plan` done, plan `ctxm/plans/AD-REQ-009.md`; main decided M1 yes, M2-M5 as read; owner answered O1-O4, O6 (no library flake: tools a listed requirement); replanned plan saved `ctxm/plans/AD-REQ-009.md`; main decided M6-M10, O7 moot; waits on owner O8, O9 and the go for C1); wiki root at 10 items; minimum npm record count (problem-solver r2: owner's
  call); proposal audit-date-from-data.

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
2. 1C's advisory list goes to the owner before any reviewer blocks on it. When 1C and 1D are merged: T-1 (milestone
   1 test), then W1, then milestone 2/3 waves. Delete milestone 1's task folders after W1.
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
