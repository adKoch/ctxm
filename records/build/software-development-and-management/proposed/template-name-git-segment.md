---
id: TSK-nnn
title: A template name with a `.git` segment is refused as an invalid name, not a failed write
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-018]
scope: []
wiki: []
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-018 reviewer]
approved_by:
---
## Must read

## Goal
`composeTemplate` with `{"name":".git","join":"copy","sources":["rust"]}` passes the core's name check and only
fails in the git adapter's write: `500 write-failed`, "the library could not be written: invalid path:
'local/templates/.git/template.toml'" (found probing TSK-018's server at c4bdbe9; nothing was written). The contract
gives an invalid name `400 invalid-name` with the core's reason, so the UI shows a server failure for a user's
typing mistake. The outcome wanted: a name the library cannot store is refused by the name check, before any write,
with a reason that names the segment.

## Acceptance criteria
```gherkin
Scenario: a name the library cannot store is an invalid name
  Given a library with a template `rust`
  When a template is composed by copy or link with the name `.git` (or a segment `.git` inside it)
  Then it is refused as an invalid name naming `.git`, and the library has no new commit
```

## Out of scope
- Other reserved names (`reserved-paths-research.md`).

## Testing notes
Compose over the API and through the core with the name; compare the library's commit before and after.
