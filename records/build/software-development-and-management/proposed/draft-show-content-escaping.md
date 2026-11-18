---
id:
title: "ctxm draft show <file>: print file content with the diff's content escaping"
status: proposed
requirement: REQ-009
release: 0.7
milestone:
branch:
depends_on: [TSK-161]
scope: [crates/core/src/library/mod.rs, crates/cli/src/commands/draft/show.rs, docs/cli.md, wiki/pages/cli/draft-command/README.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: TSK-161 worker
approved_by:
---
## Goal
`ctxm draft show <file>` prints each line of a resulting file escaped with the name grammar (`escaped`): a double
quote shows as `\"` and a backslash as `\\`, so a line like `Use "nix".` reads `Use \"nix\".`. `ctxm diff` prints
file content with the content grammar instead (only control and invisible characters escaped; docs/cli.md, Output),
which reads as the file does and is just as safe. The core's function for it, `escaped_keeping_lines`, is
`pub(crate)`, so the CLI cannot use it without a second escaping function (ADR-014: one function). The owner should
read the file's lines in `draft show` as in `diff`.

## Acceptance criteria
```gherkin
Scenario: content reads as the file does
  Given a draft whose CLAUDE.md has the line Use "nix". and a line with a tab
  When the owner runs ctxm draft show CLAUDE.md
  Then the first prints with its quotes as they are and the tab prints as \u{9}, as ctxm diff prints them
```

## Constraints
- Behaviour of `diff`, porcelain fields and error messages unchanged.

## Testing notes
- Compare `ctxm draft show <file>` with `ctxm diff` output for the same content.
