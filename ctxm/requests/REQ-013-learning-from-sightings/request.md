---
id: REQ-013
title: Learning from sightings - a general loop that turns any problem agents meet while working into a lasting prevention
status: parked (candidate after 0.8, for a new librarian version in the template library)
owner: adam koc
approved_by:
release: none (after 0.8; owner 2026-11-21)
source: ctxm/discussions/2026-11-21-learning-from-sightings.md
---
# REQ-013: learning from sightings

## Goal
The methodology learns from its own operation. Any problem an agent meets while working, not on its item (sessions
interfering with each other, a tool that misbehaves, a doc that misled, a step that keeps failing the same way, a
rule that existed but was not seen), is kept, its cause is found, and a prevention is put where the next agent will
meet it. Most of this runs without the owner; the owner decides only what changes the rules.

Worked example (the case that raised it): parallel sessions stop each other's processes with `pkill`. A rule
against it already exists (`.claude/rules/ctxm-project.md` rule 4) but loads only for code paths, so the agents
never saw it. The loop must find that cause on its own and propose the fix.

## Requirements
1. **Report.** Every role can end a report with `Sighting: <what happened, the evidence, which task>` for a problem
   it met that is neither a finding on its item, a docs gap nor proposed work. main saves each in
   `ctxm/sightings/<date>-<slug>.md` with the reporter and the task, and passes it on verbatim.
2. **Cause.** Each new sighting goes to `problem-solver`, which writes into the sighting's file: what caused it, what
   in the setup should have prevented it (a rule, a page, a script, a role's instruction), and why it did not: the
   prevention was missing, wrong, not loaded for that agent, not linked from the plan, or ignored.
3. **Prevention.** The same analysis names one prevention, of one kind:
   - **fix**: a script or tool changed so the problem cannot happen;
   - **knowledge**: a wiki description of the hazard, and the plan items it concerns link it;
   - **reach**: an existing rule or page made to reach the agents that missed it;
   - **lesson**: a new or changed rule;
   - **guard**: a check or hook that refuses the action.
4. **Without the owner.** A fix inside an approved request set that changes no behaviour, a knowledge entry (no
   rule line) and the planner linking it from the items it concerns are done in the normal flow (a fix item, the
   librarian's batch, the next plan) without asking.
5. **With the owner.** A reach, lesson or guard changes rules, role files, managed files or adds code that runs, so
   it goes to the owner as a question with the analysis; once approved it is placed where the agents it concerns
   load it, never only in the wiki.
6. **Recurrence.** Each sighting's file says what a repeat would look like. A new sighting matching a closed one
   reopens it: its prevention failed, and the analysis starts again from why. main tells the owner of every
   reopening.

## Acceptance
```gherkin
Scenario: a sighting is kept and passed on
  Given an agent's report ends with a Sighting line
  When main acts on the report
  Then ctxm/sightings/ holds it with the reporter and the task, and the owner sees the text unchanged

Scenario: the cause of an unseen rule is found
  Given the pkill sighting and rule 4 scoped to code paths
  When problem-solver analyses it
  Then the sighting's file names rule 4, says it was not loaded for a shell-only agent, and proposes a reach

Scenario: a knowledge entry needs nobody
  Given a sighting whose prevention is knowledge
  When the group is done
  Then the wiki describes the hazard with its source, adds no rule line, and the next plan's items it concerns link it

Scenario: no rule changes without the owner
  Given a sighting whose prevention is a reach, lesson or guard the owner has not decided
  Then no rule file, role file, managed file or hook has changed because of it

Scenario: a repeat reopens the sighting
  Given a closed sighting with its prevention in place
  When an agent reports the same problem again
  Then the sighting is reopened, its analysis restarts from why the prevention failed, and the owner is told
```

## Out of scope
- Any rule, role, template or hook change without the owner's approval.
- Metrics on sightings (REQ-009 in the template library covers metrics).
- Problems found in the product (findings, defects): they keep their own flow.

## Notes on feel and risk
- Requirements 1, 2, 5 and 6 change role files and `CLAUDE.md` sections that come from the templates
  (release-planning and others); they fit the template library, so every project gets the loop through `ctxm update`.
- A sighting needs evidence; one that is a finding on the agent's own item stays a finding, or the line becomes noise.
- Every line added to an agent's context costs tokens on every run: a prevention goes only to the roles it concerns.
- The loop must not loop: an analysis that itself meets a problem reports a sighting, it does not fix its own setup.

## Questions for the owner
1. Write this as a request set in the template library (every project gets it), or project-only here, in the
   project's own layer?
2. Is the split in requirements 4 and 5 right, or may more run without you (for example reach: making an existing
   rule load for more agents)?
3. The pkill case itself: apply its prevention now as the loop's first run, or wait until the loop exists?
