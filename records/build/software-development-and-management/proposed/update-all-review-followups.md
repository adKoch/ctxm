---
id: TSK-nnn
title: update --all warning counts untracked edits; literal pathspec; a failed registry save still reports the apply
status: proposed
requirement: REQ-001
release: 0.1
milestone:
branch:
depends_on: [TSK-016]
scope: [crates/cli/src/commands/update/working_tree.rs, crates/cli/src/commands/update/working_tree/tests.rs, crates/cli/src/commands/apply.rs, tests/e2e/tests/cli_update_all*.rs, tests/e2e/tests/cli_apply*.rs, docs/cli.md, wiki/pages/cli/**]
wiki:
rounds: { review: 0/3, defect: 0/3 }
found_by: [TSK-016 reviewer]
approved_by:
---
## Goal
Filed by the Leader from the TSK-016 review (verbatim), with the Leader's decisions:

1. crates/cli/src/commands/update/working_tree.rs:47 — the warning check leaves out untracked files. A project whose
   ctxm-written files were never committed, then edited, gets no warning. Yet an update over them cannot be undone
   with git, which is the risk ADR-004 decision 8 guards against. Leader: untracked files outside `.ctxm/` count.
2. crates/cli/src/commands/update/working_tree.rs:57 — `options.pathspec(inside)` reads the path as a glob pattern. A
   project folder whose name holds `*`, `?` or `[` inside a larger repository may check the wrong files.
3. crates/cli/src/commands/apply.rs:53 — when the registry save fails after the write, `?` returns before
   `print_written`. The exit is 1 and the error says the template was applied. The `applied` porcelain record and
   the written summary are not printed, so a script sees only the error even though the files and history were
   written.

Also: proposed `no-home-message-registry` (the no-home error does not mention XDG_DATA_HOME).
