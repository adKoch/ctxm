---
id: TSK-nnn
title: "A draft's variable values can be set from the CLI"
status: proposed
requirement: REQ-009
release: 0.8
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: Leader (template work, ai-directives REQ-008, 2026-11-20)
approved_by:
---
## Goal
A draft holds the project's variable values (`[values]` in `.ctxm/draft/draft.toml`), but no command sets them:
`ctxm apply --var` needs a template name and refuses with none, and `ctxm draft` has no `--var`. Today the only way is
to edit `.ctxm/draft/draft.toml` by hand, which the `ctxm` template forbids agents. Found while drafting ctxm's own
setup: `agents-metawork` now has `wiki_path`, `wiki_index`, `wiki_page_words`, `wiki_folder_items` that ctxm must set.
Not a correction (new behaviour): goes to the owner with 0.8 planning.

## Acceptance criteria
```gherkin
Scenario: Setting a value on a draft
  Given a draft with agents-metawork
  When main sets wiki_path to "wiki" on the draft
  Then ctxm draft show renders "wiki" in place of the default, and applying the draft keeps the value in the lock

Scenario: Applying the draft with a value
  Given a draft
  When main runs ctxm apply --var wiki_path=wiki --dry-run
  Then the plan uses the value instead of refusing for a missing template name
```

## Out of scope
- How the value is shown in the web UI's draft screen.
