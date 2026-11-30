# Plan AD-REQ-010: planner sizing, keep work together by default

Planner run `AD-REQ-010-plan` (2026-11-29), saved by main as written. Request set:
`/home/adam/projects/ai-directives/main/requests/REQ-010-planner-sizing/request.md` (approved 2026-11-29) and its
`doc-map.md`. Two repositories, as in `ctxm/plans/AD-REQ-009.md`:
- **L**, the library `/home/adam/projects/ai-directives`: worktrees in `/home/adam/projects/ai-directives-wt/<task>`,
  branch = task name, cut from L's `main`. Its check is `scripts/check.sh`.
- **S**, the store `~/projects/ctxm-templates` (origin github.com/adKoch/ctxm-templates).
- **P**, context-manager. Its managed files change only through `ctxm update`, run by main after the owner sees the
  diff.

The library's set, not a release plan. Behaviours: none (doc map). Domains: none. Concurrency: at most 3 workers
across both repositories, together with v0.8.1.

## Planner's findings (read-only)
- The store `~/projects/ctxm-templates` is at `907e900`, no tags; the library is at `467bd66` with AD-REQ-009 merged
  but never published (AD-B5 ruling). They differ in agents-base (`inspector.md`, `reviewer.md`, `CLAUDE.md`,
  `ctxm/planner-guide.md` A12's "Item headings", the `.claude/scripts/` collector) and release-planning
  (`release-tester.md`, `CLAUDE.md`, `ctxm/planner-guide.md`). A full publish would break acceptance 5 and publish
  code-running files the owner has not reviewed.
- No template is released (`ctxm library status`: "never released" for all 13). context-manager pins its 7 templates at
  commit `907e900` (lock format 6; the first update with 0.8 rewrites it to format 8). Links: ctxm ← agents-base ←
  agents-metawork ← coding and release-planning ← rust, cli, multi-component, network-security, web-ui; nix has no
  link. The whole chain of 11 moves together, or the two-versions clash appears.
- The uncommitted `main/requests/REQ-009-setup-metrics/` (and REQ-010's folder, `AGENTS.md`, `architecture-playground/`,
  `ideas/`) are untracked in L's main checkout: no effect on branching. The check's hidden-character scan covers
  untracked files (`scripts/lib/hidden-characters.sh:16`), so a failure only on main would come from them. Any commit
  main makes in L names its paths, so REQ-009 never rides along.
- v0.8.1's AD-F1 is in flight in L, AD-F2/AD-F3 planned; none touches planner files.
- The doc map's question 4: Milestone 4 is context-manager's REQ-010 (`REQ-010-4*`); CLAUDE.md's line is stale.

## Group A: the planner keeps work together; context-manager plans with it, and Milestone 4 is cut again on paper (1 work item)
Demo for the owner:
- the library diff of the planner's text;
- the incoming `ctxm update` diff of context-manager: only the planner's guide and the planner role's sections;
- the paper plan of Milestone 4 beside 0.8's real one.

**A1 standard-worker: the sizing text** (task `AD-REQ-010-A1-planner-sizing-text`)
- What, why: requirements 1-8 go into the planner's text, so plans start from one item per group and domain and split
  only for a named reason.
  - The guide gets the size rule, the four split reasons, the floor, the sweep, replans widening first, and the
    per-group count. Its example shows a `split:` reason and no planned `problem-solver` line.
  - "Split larger ones along files" goes.
  - The planner's report states every split's reason and every group's count.
  - coding, multi-component and rust stop adding split axes, as requirement 7 words it.
  - The release example gets the same count and `split:` (main's Q-M2).
- split: none. One coherent text change; one inspector reads it in one sitting.
- after: none. Takes the first free worker slot.
- scope (L only):
  - `ctxm/agents-base/ctxm/planner-guide.md`
  - `ctxm/agents-base/.claude/agents/planner.md`
  - `ctxm/coding/.claude/agents/planner.md`
  - `ctxm/multi-component/.claude/agents/planner.md`
  - `ctxm/rust/.claude/agents/planner.md`
  - `ctxm/release-planning/ctxm/planner-guide.md` (per Q-M2)
- Trivial: no. It is text, but it changes how every project plans, and acceptance 1 is a reading check, so the
  inspector runs.
- boundary: no. The planner files' frontmatter (`name`, `model`, `tools`) stays exactly as it is; a change there would
  be a tool config and needs the owner.
- Behaviours: none. CLI, contract, packages: none.
- done when:
  - each of requirements 1-8 is in the named files;
  - no text tells the planner to split along files, domains or components by itself;
  - the `multi-component` section no longer contradicts itself;
  - both examples show no planned `problem-solver` line, show a `split:` reason and a heading with its item count, and
    agree with the guide's "Item headings" section;
  - every changed text stays under the section heading it had, so markdown-merge puts it where it was in a project;
  - nothing outside the scope changed;
  - L's `scripts/check.sh` passes.
- read: `/home/adam/projects/ai-directives/main/requests/REQ-010-planner-sizing/request.md`  # the wording to carry,
  requirement 7 word for word; first
- read: `/home/adam/projects/context-manager/ctxm/discussions/2026-11-29-planner-proposal.html`  # main's proposal the
  owner agreed to; for the intent behind each rule
- read: `/home/adam/projects/context-manager/ctxm/planner-guide.md` and
  `/home/adam/projects/context-manager/.claude/agents/planner.md`  # how agents-base, release-planning and the domain
  sections merge into one file in a project; before moving any text between sections
- read: `/home/adam/projects/ai-directives/docs/metrics-format.md`, "The roll-ups"  # item headings are what the
  roll-ups read; a new heading or `split:` form must not make a false item

**A2 inspector ∥ reviewer** on A1.
- caselist: no.
- The inspector reads the result against acceptance 1 and against requirements 2 and 7 word for word.

**A3 main: publish A1 to the store** (task `AD-REQ-010-A3-publish`)
- after: A1 merged in L; Q-M1 answered.
- What, why: S gets the A1 merge's diff and nothing else, so P's update can touch only the planner's files
  (acceptance 5). AD-REQ-009's unpublished files stay out (AD-B5 ruling: code-running files wait for the owner's
  review).
- If the diff does not apply cleanly to S's fragments, it goes to `problem-solver`.
- One S commit `AD-REQ-010: planner sizing`, pushed to S's origin.
- done when: `git diff 907e900` in S shows only the files in A1's scope.

**A4 main: first releases of the chain** (task `AD-REQ-010-A4-releases`)
- after: A3; Q-O1 answered.
- `ctxm template release <t> <version>`, in link order: ctxm, nix, agents-base, agents-metawork, coding,
  release-planning, rust, cli, multi-component, network-security, web-ui.
- Each release is shown to the owner and released with `--yes <identifier>` from its `--dry-run`. Then commits and
  tags are pushed to S's origin.
- done when: `ctxm library status` lists none of the 11 as `unreleased`, `unversioned` or `links-older`.

**A5 main: `ctxm update --dry-run` in context-manager** (task `AD-REQ-010-A5-update-context-manager`)
- after: A4.
- `ctxm update --dry-run` and `ctxm diff --incoming` (both read-only), saved to the task's workspace.
- If any managed file other than `ctxm/planner-guide.md` and `.claude/agents/planner.md` changes, stop and come back.
  The rewrite of `.ctxm/ctxm.lock` (format 6 to 8) is ctxm's state, not a managed file.

**A6 reviewer on A5's incoming diff** (same task as A5)
- Acceptance 1 and 5 on the rendered result. Read-only.

**A7 main: the update** (same task as A5)
- after: A6 passed; the owner saw the diff.
- At a moment no agent is running in P (as AD-C3 did): `ctxm update --yes <identifier>`.
- done when: `ctxm status` exits 0 with no "never released" warning; one commit
  `main: templates released, planner sizing (AD-REQ-010)`; pushed.

**A8 planner: Milestone 4 cut again on paper** (task `AD-REQ-010-A8-dry-run-m4`)
- after: A7. Before starting, main checks that the planner agent's role file in use is the updated one (its
  "## Components" section has no "Split items along component boundaries"). If not, start it in a session opened after
  the update.
- What it gets:
  - **Part 1, the cut.**
    - The new text: P's `ctxm/planner-guide.md` and `.claude/agents/planner.md` after A7.
    - P's request set `ctxm/requests/REQ-010-template-versions/` (`request.md`, `doc-map.md`).
    - Milestone 4's part of `ctxm/plans/v0.8.md`, at P commit `8d25cba5`: lines 759-922 ("## Milestone 4"), 1669-1817
      ("## Milestone 4 additions (REQ-010)") and 2122-2375 (the addendum, with 4K's split, 4Kd and the problem-solver
      items).
    - The code as Milestone 4 found it: commit `0a219ab9` (4A's branch point), read with `git show`.
    - It cuts the same work again: nothing built, read-only.
    - Its items get new names `AD-REQ-010-A8-p<id>-<slug>`, never a 0.8 name, so no metrics line is counted into it.
  - **Part 2, a paper replan** (acceptance 3).
    - Old plan: the paper plan from part 1.
    - Exception: `ctxm/main/decisions-0.8.md`, entry "23:11 4Ka submitted", ruling 1 (the follow-up that became 4Kd in
      0.8).
    - Started: the paper items whose work 0.8 had merged by then (4A-4J and 4Ka's part).
- Where it is saved: main saves both parts in
  `/home/adam/projects/ai-directives/main/requests/REQ-010-planner-sizing/dry-run-milestone-4.md`. It adds a
  three-line comparison: 0.8's 16 work items against the paper count, and each paper split's reason. It is committed in
  L with that request folder only (paths named, REQ-009 left out), per Q-M3.
- done when:
  - part 1 has at most 8 work items, or every item beyond 8 names its reason;
  - every split carries one of `parallel`, `size`, `risk`, `pattern`;
  - every group heading states its count;
  - part 2 widens an unstarted item, or names `split:` on any item it adds.
- Not met: main brings it to the owner. The numbers are starting points (request, notes).

**Librarian:** the maintenance batch after group A, with A1's and A8's `Docs:` lines.
- The doc map's optional glossary line (sweep, split reason) waits on the owner's answer to its question 2.
- The doc map expects no reconcile batch, because no outline changes.

Counts: group A, 1 work item (A1, no split). Steps A3-A8 are main's, the reviewer's and a planner run; none takes a
worker slot.

## Questions
**Q-O1 (owner, blocks A4): the versions of the library's first releases.**
- All 11 templates in context-manager's chain need one (ctxm, nix, agents-base, agents-metawork, coding,
  release-planning, rust, cli, multi-component, network-security, web-ui).
- Which numbers?
- Release godot and game-code too, for the games' next update, or leave them on commit pins?

**Q-M1 (main, blocks A3): publish only A1's diff to the store.** This is my reading of the AD-B5 ruling and acceptance
5. AD-REQ-009's unpublished text includes A12's "Item headings" section in the planner guide. That section is text,
not code, but it is not a REQ-010 section. Should it ride along, or stay out (strict acceptance 5)? Or should the owner
review the collector first and publish AD-REQ-009 as its own earlier release? Then REQ-010's release on top of it would
still give a planner-only diff.

**Q-M2 (main): the release example is in A1.** I put `release-planning/ctxm/planner-guide.md` in scope. In
context-manager both examples sit in one "Plan format" section, and requirements 6 and 8 would otherwise hold for only
one of them. That is a sixth file and one more changed template. Drop it if you read requirement 8 as the agents-base
example only.

**Q-M3 (main): where the paper plan is saved.** I propose the library's request folder, so the evidence travels with
the request. That means committing `main/requests/REQ-010-planner-sizing/` in L with the paths named, which earlier
sessions left to "the library session". The alternative is P's `ctxm/discussions/`. It should not go in
`ctxm/plans/`: it is no plan to run.

## main's answers (2026-11-29)
- **Q-M2:** kept in scope. Requirements 6 and 8 speak of the plan format, and in a project both examples are one
  section.
- **Q-M3:** the library's request folder, committed with its paths named.
- **Q-M1:** taken to the owner with Q-O1: whether AD-REQ-009 is published first is the owner's review of the collector
  (AD-B5 ruling), not main's to settle.
- **Q-O1 answered** (owner 2026-11-29): "All 0.1.0". The 11 templates of context-manager's chain get 0.1.0. godot and
  game-code were not named; they stay on commit pins (main's reading, not in this set's scope).
- **Q-M1 answered** (owner 2026-11-29): "Only REQ-010's change". A3 publishes A1's merge diff alone; AD-REQ-009's
  unpublished files (A12's "Item headings" included) stay out until the owner's review of the collector.
