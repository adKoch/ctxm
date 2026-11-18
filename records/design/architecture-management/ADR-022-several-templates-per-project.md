---
id: ADR-022
title: A project holds an ordered list of templates, planned as one flattened whole
status: accepted
date: 2026-11-18
deciders: Leader, within REQ-009 (approved by the owner on 2026-11-18, "Approve")
amends: v0.1-plan's Leader decision "one template per project"; ADR-003 §5 (join by link) is reused, not changed
---
## Context
REQ-009 lets a project carry several templates and a layer of its own files, and lets the owner preview the result
before applying. Today the lock already stores `[[templates]]` as a list, but every managed file names one template,
apply refuses a second one, and update combines one template onto each file's stored original. A file that two
templates write (`CLAUDE.md`, the agent files) would lose one template's parts on the other's update.

## Decision
1. **One whole:** a project's templates, in the order they were added, are flattened as one in-memory links-only
   template (REQ-009 §2.1), with today's rules: a template reached twice is included once, the same entry is applied
   once. The project's own layer (§2.5) comes last, on top of every template.
2. **Every plan starts from the whole:** apply (adding a template), update (one template or all), unapplying one
   template and applying a draft all plan the new whole onto each file's stored original and merge with the file on
   disk three ways, as update does today. Unapplying the last template keeps today's behaviour (no library needed).
3. **Lock format 5:** a managed file records every template that contributes to it, so status, update and unapply
   know which files a template touches. A format-4 lock reads as a list of one, with no migration step.
4. **A draft** is the list of templates, the variables, the library commit and the own layer's fragments, stored in
   `.ctxm/`. Previewing a draft and applying it run the same planning, so the preview is what apply writes.
5. **Attribution** (which template, or the own layer, each part of a resulting file comes from) is part of the plan's
   result, so the CLI, the API and the web UI show the same marks.

## Consequences
- Update and unapply of one template read the library; only unapplying everything works without it.
- Plan identifiers get a new version tag; identifiers printed by 0.6 are not accepted by 0.7 (a fresh dry run is
  needed, as after any library change).
- The registry already maps a template to many projects; a project appears under each of its templates.
