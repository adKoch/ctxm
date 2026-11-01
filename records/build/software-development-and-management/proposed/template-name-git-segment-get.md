---
id:
title: "Server: getTemplate answers 404 for a template name with a `.git` segment; compose and the description save answer 400 invalid-name"
status: done in TSK-078
requirement: REQ-003
release: 0.3
milestone:
branch:
depends_on: [TSK-077]
scope: [crates/server/src/api/template.rs, crates/server/tests/contract/, tests/e2e/tests/server*.rs, docs/api/openapi.yaml, docs/api/README.md, wiki/pages/server/**, web/stub/]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-077 reviewer
approved_by:
---
## Goal
Since TSK-077, `composeTemplate` and `setTemplateDescription` check a template name with the core's `check_storable`,
so `a/.git` is `400 invalid-name`. `getTemplate` (and with it `previewTemplate`, if it shares `read_manifest` in
`crates/server/src/api/template.rs`) checks with `check_relative`, which lets a `.git` segment through, so the same
name is `404 template-not-found` there. The TSK-077 task item assumed all three answer alike ("as compose and
getTemplate answer"). A page or a client that reads a name with a `.git` segment gets "not found" for a name the
library can never hold, and the API docs need a footnote for the one operation that differs.

## Acceptance criteria
```gherkin
Scenario: a name the library cannot store is invalid on every template operation
  Given a template name with a `.git` segment, such as a/.git or .GIT/x
  When the page reads, previews, composes or describes it
  Then each answers 400 invalid-name, and nothing is written
```

## Out of scope
- Fragment paths (`getFragment` keeps `check_relative`: a fragment path is not a stored folder name).

## Testing notes
- The contract tests and the e2e server tests; the openapi descriptions of the template operations.
