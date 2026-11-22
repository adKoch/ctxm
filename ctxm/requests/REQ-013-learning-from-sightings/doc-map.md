# Doc map: REQ-013 learning from sightings (general loop)
Checked 2026-11-21 against `.claude/rules/ctxm-project.md`, `.claude/agents/*.md`, `ctxm/outlines/`, `wiki/pages/`.
Re-run on the widened set; replaces the pkill-specific map.

Common facts
- No page in the wiki mentions sightings, hazards, `pkill` or processes on a shared host (grepped). `ctxm/sightings/`
  does not exist; no sighting is saved.
- No outline topic covers sightings, a hazard page or main's process (`ctxm/outlines/`: cli, coding, multi-component,
  network-security, nix, rust, web-ui). Process is already a proposal: `ctxm/proposals/process-outline-topic.md`.
- Report lines today: `Docs:` (workers, inspector, reviewer, release-tester, problem-solver) and `Proposed:` (all
  roles). No `Sighting:` line in any role file. Role files and `CLAUDE.md` are template-managed, not wiki.

## 1. Report
**Pages**
- None. The role files hold the report lines; the wiki does not restate them (limit: no page restating a template file).
- `wiki/pages/development/wiki-pages.md` (521 words, reviewed 2026-11-20): how to write a page; says nothing about
  report lines. No change needed.
**Missing**: none for the wiki. A sighting is not a `Docs:` line (a docs gap) nor a `Proposed:` line.
**New spaces**: `ctxm/sightings/` (main's folder, not the wiki): one file per sighting, `<date>-<slug>.md`: what
happened, evidence, reporter, task, then the analysis (requirement 2), state (open, decided, closed) and the
recurrence description (requirement 6). It needs a line in `ctxm/README.md` (managed: the template owns it).

## 2. Cause
**Pages**
- `.claude/rules/ctxm-project.md` rule 4 (current): the worked example's rule. Its `paths:` front matter lists only
  `crates/**/*.rs`, `web/src/**/*.ts|svelte`, `tests/**`, `scripts/**/*.sh`, so it is not loaded for a shell-only
  agent. This matches the acceptance case.
- `wiki/pages/development/git-work/worktrees.md` (current): shell limits and temporary files in worktrees; says
  nothing on processes. Closest model for a page about working next to other sessions.
- `wiki/pages/development/scripts.md`, `wiki/guidelines.md`: where a prevention of kind fix or knowledge would be
  found; checked current.
**Missing**: no page tells where each kind of rule or knowledge loads (which agent sees which file). The role files and
`.claude/rules/*.md` front matter are the facts; this is the template's to state, not a wiki page.
**New spaces**: none; the analysis lives in the sighting file.

## 3. Prevention (fix, knowledge, reach, lesson, guard)
**Pages**
- **fix**: `development/scripts.md` and `development/script-budgets/` change with the script; the librarian's
  maintenance batch handles them as it does for any changed file.
- **knowledge**: the hazard page below.
- **reach, lesson, guard**: rule files, role files, hooks: not wiki. The wiki only links.
**Missing**: the hazards page (below). Not written now: no sighting exists, and `ctxm/proposals/known-hazards-page-timing.md`
leaves it to the maintenance batch. The pkill hazard is known from the discussion only, not from a saved sighting
(see questions).
**New spaces**: `wiki/pages/development/known-hazards.md`, written by the first maintenance batch that finds a
sighting whose prevention is knowledge (or any decided sighting).
- Covers: per hazard: what happened, the evidence, source (sighting file, task), state (undecided; rule `<n>` in
  `<file>` approved on `<date>`; knowledge only). No rule line unless the owner decided one; a decided rule is
  pointed to, never copied.
- Linked from `development/README.md` (8 items, room for 2) and the top index "Where to look first"; `covers:` the
  paths the hazards concern (as fits: `scripts/**`, `.claude/**`).
- Plan items link to it where it concerns them (requirement 4). 600 words; split by area (processes, files, git)
  into a folder before it grows.

## 4. Without the owner
**Pages**
- `known-hazards.md` (new) is the knowledge entry the librarian writes in its maintenance batch.
- The planner reads `ctxm/planner-guide.md`, not the wiki; linking is the planner's step, so the hazard page needs a
  stable path and one line per hazard saying which kind of work it concerns, so items can link by name.
**Missing**: none beyond requirement 3.
**New spaces**: none.

## 5. With the owner
**Pages**: none. A reach, lesson or guard is placed in a rule file, role file or hook, never only in the wiki. The
hazards page changes the entry's state to "rule `<n>` in `<file>`, approved `<date>`" after the owner decides.
**Missing**: none. **New spaces**: the target rule or role file, chosen per sighting by the owner.

## 6. Recurrence
**Pages**: none today. `known-hazards.md` marks an entry "reopened `<date>`: prevention failed" when main reopens it,
so the page does not say a hazard is handled when it is not.
**Missing / New spaces**: none beyond the sighting file's recurrence section (requirement 1).

## Behaviours
- **Touched** (glossary `wiki/pages/glossary/behaviours.md`): none; the glossary is empty.
- **New**: none proposed. The loop is what agents and main do with reports, not what a user does in one interaction
  with the product; it crosses no code domain (`crates/`, `web/src/`).
- **Same as**: none.

## Cross-checks
- The request notes the loop goes into the template library (owner question 1). If so, the known-hazards page and the
  sighting folder have no outline topic; the librarian needs one (for example a "process" topic, see the open
  proposal) or the page stays project-only.
- Gaps: a `Must cover`/`Assumed` line the project would need is missing for "where each kind of rule loads" (the
  loop's reach decision depends on it).
