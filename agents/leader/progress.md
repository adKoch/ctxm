# Leader progress (resume point)

## Now
- 2026-10-11: TSK-001 completed (309db45), TSK-002 completed (b0d35e0). Remote github.com/adKoch/ctxm (private,
  ADR-010); push after each merge.
- 2026-10-11: milestone 1 done: TSK-001..004 merged, milestone test passed (e2e tests merged d4c897d), librarian batch 3251a60.
- 2026-10-11: owner decisions ADR-011 (named merge types, no replace marker) and ADR-012 (reviewer decides dependencies; impactful → owner). Milestone 2 re-cut; TSK-005 (merge types) dispatched.

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus; worker: inherit, worktree) told to read and
follow its role file.

## Next
1. TSK-005 submission → reviewer (relay verbatim incl. Dependency: lines) → merge, check, push.
2. Next librarian references batch: give handler tasks `core/formats/handler-pitfalls.md` as must-read.
3. Owner to approve TSK-006..008 (inbox items that change behaviour); TSK-009 is a correction. Write their items after TSK-005 merges (scopes against the new code).
4. Then TSK-010..012 (library model, rendering, git adapter; C toolchain in the flake for TSK-012).

## Open with the owner
- Approve TSK-006..008 (the three milestone-1 inbox items that change behaviour).

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included (TSK-002 round 1: a shortened relay produced a
  false finding).
- Check a task's scope against the code merged before it starts (TSK-003/004 scopes named `formats/`, TSK-002 built
  `crates/core/src/<format>/`).
