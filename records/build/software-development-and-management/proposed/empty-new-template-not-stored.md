---
id:
title: "Core: a new template with nothing in it is planned as no change and never stored"
status: done in TSK-091
requirement: REQ-004
release: 0.4
milestone:
branch:
depends_on: []
scope: [crates/core/src/library/author/**, crates/cli/src/commands/template.rs, tests/e2e/tests/cli_template_refusals.rs, docs/cli.md, wiki/pages/core/authoring.md, wiki/pages/cli/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by:
  - TSK-083 worker
approved_by:
---
## Goal
`plan_new_template` with no description, no variables and no entries plans the `template.toml` text `""`. Its
`manifest_changed` is `checked.manifest != stored.text` (`author/mod.rs`), and a new template's stored text is also
`""`, so the plan `changes_nothing()`; the git library then writes nothing and returns the tip as if it had stored
it. `AuthorPlan::manifest_changed` documents "always for a new template". A front end that reports the returned
commit says the template was created when it was not. TSK-083 works around it: `ctxm template new <name>` without
`--description` is refused ("an empty template cannot be stored yet"). The server's create (TSK-084) may meet the
same case.

## Acceptance criteria
```gherkin
Scenario: an empty new template is stored
  Given a library without the template "empty"
  When a new template "empty" with no description, variables or entries is planned and stored
  Then the library has one more commit holding local/templates/empty/template.toml, and ctxm templates lists it

Scenario: the CLI creates it
  When I run ctxm template new empty
  Then it prints Created template empty at commit <c> and exits 0
```

## Out of scope
- Any other authoring behaviour.
