---
id: TSK-nnn
title: CLI follow-ups from wave 4 reviews — stable porcelain warnings, core-decided "nothing managed", stale comment
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-031, TSK-033]
scope: [crates/cli/src/commands/apply/review.rs, crates/cli/src/porcelain.rs, crates/cli/src/commands/diff.rs, crates/library-git/src/create.rs, crates/library-git/src/tests/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-031 reviewer, TSK-033 reviewer]
approved_by:
---
## Goal
Filed by the Leader from non-blocking review items (verbatim):

TSK-031 reviewer, suggestion 2: crates/cli/src/commands/apply/review.rs:66 `nothing_managed` — It works out "no file
managed" in the CLI by checking whether every file is `Skip`. `plan.history().files.is_empty()` says the same thing
straight from the core, which keeps to the constraint that the CLI decides nothing about content. The result is the
same today.

TSK-031 reviewer, suggestion 3: crates/cli/src/porcelain.rs `warning` record — The third field is the core's English
sentence (`WarningKind`'s Display). Porcelain records are meant to keep their fields stable, and that wording can
change. A fixed word per warning kind, like the `mark` reasons, would be steadier for scripts.

TSK-033 reviewer, nitpick 2: crates/cli/src/commands/diff.rs:63. The comment on `check_all_readable` still names only
"a symlink … or a folder". A permission failure now also lands there as `ReadFailed`.

TSK-033 reviewer, suggestion 1: crates/library-git/src/create.rs:110 `not_opened`. No test covers it: escaping the
`OpenError` text a second time passes all tests.

The outcome wanted: porcelain warnings are stable for scripts, the CLI takes "nothing managed" from the core, the
comment is true, and `not_opened` is covered.
