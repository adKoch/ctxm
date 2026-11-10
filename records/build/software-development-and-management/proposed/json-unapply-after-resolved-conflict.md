---
id:
title: "JSON unapply after a resolved conflict leaves the template's keys and array entries"
status: became TSK-124
requirement: REQ-005
release:
milestone:
branch:
depends_on: []
scope: []
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - Leader (2026-11-10, owner's install smoke test of v0.5.0 in a scratch home)
approved_by:
---
## Goal
After a `.claude/settings.json` went through `ctxm update` → conflict → hand edit → `ctxm resolve`, `ctxm unapply`
took out `CLAUDE.md` but left the template's own, unedited entries in the settings: the array entry
`"Bash(git status)"` and the `hooks` key. ADR-020 §6 / REQ-005 §4: unapply takes the template's keys and array
entries out and keeps the project's. On a project with no conflict history, unapply worked (byte-identical restore;
with a local edit only the edit stayed), so the resolved conflict looks like the trigger. To be confirmed by a test
first: it may be the expected result of the hand resolution (the resolved file differed from both sides).

## Observed (v0.5.0, sandbox HOME, local library)
1. Template `base` (folder add): `.claude/settings.json` with `permissions.allow` `["Bash(ls)", "Bash(git status)"]`,
   a Stop hook, `"model"`; project file with its own `allow` entries and `"model"`. `ctxm apply base`: correct.
2. Library change to the hook command, project adds an `allow` entry; `ctxm update`: correct, both kept.
3. Template adds `"env": {"LEVEL": "1"}`; update; then both sides change `LEVEL` (project `mine`, template `theirs`);
   update → CONFLICT (whole-region markers). Hand edit keeping `LEVEL: "mine"` and the template's hook; `ctxm resolve`.
4. `ctxm unapply` (exit 0): `CLAUDE.md` removed, settings unchanged — `"Bash(git status)"`, the hook and `env` stay.
   `ctxm status` before unapply said `modified`.

## Acceptance criteria
```gherkin
Scenario: unapply after a resolved conflict
  Given a JSON file whose update conflict was resolved by hand, keeping a local value for the conflicted key
  When the template is unapplied
  Then the template's keys and array entries the project never edited are taken out, and the local edits stay
```

## Release notes
- `ctxm unapply` takes a template's JSON keys out also after a conflict on that file was resolved.
