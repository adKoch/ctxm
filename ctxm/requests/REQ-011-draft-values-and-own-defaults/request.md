---
id: REQ-011
title: A draft's variable values from the CLI, and unapplying an own part that uses a template's default
status: approved
owner: adam koc
approved_by: adam koc (chat, 2026-11-20 — "All those approved. Let's begin")
release: 0.8
source: ctxm/discussions/2026-11-20-migration-and-0-8.md; archive proposals draft-variable-values.md and
  own-part-render-without-template-defaults.md (owner 2026-11-19: "Keep for 0.7", fix in 0.8)
---
# REQ-011: draft values and own-part defaults

## Goal
A project's setup can be changed entirely through ctxm commands, values included, and a project with own parts can
always be taken out of ctxm.

## Requirements
1. **Values on a draft.** A draft's variable values (`[values]`) can be set and removed with a ctxm command; `draft
   show` renders with them, and applying the draft keeps them in the lock. Today `ctxm apply --var` needs a template
   name and `ctxm draft` has no way to set a value, so the only way is to edit `.ctxm/draft/draft.toml` by hand,
   which agents may not do. Found while moving ctxm onto its templates (the wiki settings `wiki_path`, `wiki_index`,
   `wiki_page_words`).
2. **`ctxm apply --var` with the draft.** Applying the draft takes `--var` the same way applying a template does,
   instead of refusing for a missing template name.
3. **Own parts and template defaults.** Unapplying every template keeps an own part that renders a variable only a
   template's default fills, as it was rendered, instead of refusing the whole unapply (0.7's known limit,
   REL-v0.7.0-rc.1).

## Acceptance
```gherkin
Scenario: setting a value on a draft
  Given a draft with agents-metawork
  When main sets wiki_path to "wiki" on the draft
  Then ctxm draft show renders "wiki" where the default was, and applying the draft keeps the value in the lock

Scenario: applying the draft with a value
  Given a draft
  When main runs ctxm apply --var wiki_path=wiki --dry-run
  Then the plan uses the value instead of refusing for a missing template name

Scenario: an own part using a template default survives unapplying everything
  Given a project applied from a draft with [A], A declaring engine = "godot", and an own CLAUDE.md part rendering
    "{{ engine }}" with no project value for it
  When every template is unapplied
  Then CLAUDE.md keeps the own part as rendered ("godot") and nothing of ctxm is left
```

## Out of scope
- Setting values from the web UI's draft screen.
- Own parts without `render`, or using only project values and built-ins (they work today).

## Notes on feel and risk
- Data safety: the unapply fix must not write anything the owner did not see in the plan.
- The command's name and form are the planner's and workers' to propose; it follows the CLI rules (dry run, plan
  identifier).

## Decisions (owner, 2026-11-20)
- `apply --var` on a draft: "saved back into draft"; read as (owner "Take suggestions"): the values join the draft's
  values for the plan, its identifier and the lock; `apply` never writes `draft.toml`.
- Commands: `ctxm draft set-var <name>=<value>`, `ctxm draft remove-var <name>`, like the other draft edits.

## Behaviours (owner, 2026-11-20: "Take suggestions", from the doc map)
set a draft's value (cli, core); apply the draft with a value (cli, core); unapply every template keeping an own part
(cli, core).
