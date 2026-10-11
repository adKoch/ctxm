# Leader progress (resume point)

## Now
- 2026-10-11: REQ-001, ADR-001..009, v0.1 plan and TSK-001..004 approved. Wiki seeded (17494b8), references set for
  TSK-001..004 (f1fa611).
- 2026-10-11: TSK-001 completed (merged 309db45, review PASS round 2). Remote: private github.com/adKoch/ctxm (ADR-010), push after each merge.
- 2026-10-11: TSK-002 dispatched (worktree, branch task/TSK-002-strategies-text-merge); includes the Apache-2.0 switch.

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus; worker: inherit, worktree) told to read and
follow its role file.

## Next
1. TSK-002 submission → reviewer (opus, general-purpose with role file) → merge, check, push.
2. Wave 2: TSK-002. Wave 3: TSK-003 and TSK-004 in parallel (shared lines: Cargo.toml, Cargo.lock, formats/mod.rs).
3. Milestone 1 merged → tester milestone test; librarian maintenance batch.
4. TSK-007 needs a C toolchain in the flake for vendored libgit2 (ADR-009): put it in TSK-007's scope (flake.nix).

## Open with the owner
- (none)

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included (TSK-002 round 1: a shortened relay produced a false finding).
