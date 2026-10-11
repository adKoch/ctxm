---
id: TSK-nnn
title: One escaping function for template-supplied text, shared by the core and its callers
status: proposed
requirement: REQ-001
release: 0.1
milestone: <n>
branch:
depends_on: [TSK-027]
scope: [crates/core/src/library/paths.rs, crates/core/src/lib.rs, crates/core/src/library/mod.rs, crates/cli/src/escape.rs, crates/cli/src/escape/**, crates/cli/src/porcelain.rs, crates/cli/src/error.rs, crates/cli/src/commands/**, wiki/pages/cli/output-and-exit-codes.md]
wiki: [wiki/pages/cli/output-and-exit-codes.md, wiki/pages/core/library/flattening.md]
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-027 reviewer]
approved_by:
---
## Must read

## Goal
The core's `escaped` (`crates/core/src/library/paths.rs`, the `{:?}` form plus an `is_hidden` list) is
`pub(crate)`, so TSK-027 copied it as `crates/cli/src/escape.rs` (`char::escape_debug` plus its own, shorter Cf
list). TSK-013's worker hit the same wall ("`problem_with` and `escaped` were not visible outside `library/`"). The
two copies already differ: the CLI escapes `'` as `\'` (probed on 7ec1bac: a variable value `i'j` is `i'j` in the
`show` preview and `i\'j` in the `--porcelain` record), and their invisible-character lists differ. ADR-014 says
template-supplied text is always printed escaped; with two copies, a fix to one (a new Cf range, a new rule) misses
the other, and the preview and the porcelain output disagree on the same text. The outcome wanted: one escaping
function, owned by the core and used by every caller, with one documented escape grammar that the porcelain
format can promise to scripts.

## Acceptance criteria
```gherkin
Scenario: the preview and the porcelain output escape the same text the same way
  Given a template variable whose value holds a quote, an apostrophe, a backslash, a control and an invisible character
  When `ctxm show` and `ctxm --porcelain show` print it
  Then both print the same escaped text, and there is one escaping function in the workspace
```

## Constraints
- Escaping stays in the core (no terminal knowledge); the CLI only calls it.

## Out of scope
- Changing which characters are escaped beyond making the two copies one.
