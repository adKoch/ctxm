---
id: TSK-nnn
title: docs/cli.md does not say how a path that is not UTF-8 is shown in messages
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-032]
scope: [docs/cli.md]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-032 worker]
approved_by:
---
## Goal
TSK-032 made every git library error print paths like the CLI's own path messages: a path that is not UTF-8 shows each
invalid byte sequence as U+FFFD, and the text is then escaped by the one escaping function
(`wiki/pages/cli/output-and-exit-codes.md`). `docs/cli.md` ("Output") describes the escape grammar but says nothing
about paths that are not UTF-8, so a user cannot tell that `lib\xff` prints as `"lib�"`. `docs/cli.md` was outside
TSK-032's scope.

The outcome wanted: the user-facing docs say how such a path is shown, in the same words as the wiki.

## Acceptance criteria
```gherkin
Scenario: the docs say how a path that is not UTF-8 is shown
  Given docs/cli.md, section Output
  When a reader looks up how an error names a path that is not UTF-8
  Then it says each invalid byte sequence is shown as U+FFFD before escaping
```

## Out of scope
- Changing how such paths are shown.
