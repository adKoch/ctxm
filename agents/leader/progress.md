# Leader progress (resume point)

## Now
- 2026-10-11: TSK-001 completed (309db45), TSK-002 completed (b0d35e0). Remote github.com/adKoch/ctxm (private,
  ADR-010); push after each merge.
- 2026-10-11: milestone 1 merged (TSK-001..004). Librarian maintenance batch 3251a60 (handler-pitfalls.md, working-in-worktrees.md). Milestone 1 test running (tester, branch test/milestone-1).

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus; worker: inherit, worktree) told to read and
follow its role file.

## Next
1. Milestone 1 test report → defects become fix tasks; on pass merge test/milestone-1, demo summary to the owner.
2. Next librarian references batch: give handler tasks `core/formats/handler-pitfalls.md` as must-read.
3. Triage `proposed/` at the milestone: crlf-append-mixed-line-endings, vector-harness-binary-cases, handler-error-for-invalid-content, markdown-fragment-front-matter-drops-text.
4. Write milestone 2 task items (TSK-005..007). TSK-007 needs a C toolchain in the flake for vendored libgit2.

## Open with the owner
- Markdown replace-marker syntax `<!-- ctxm:replace -->` (TSK-003).
- General policy "transitive dependencies of an approved crate are accepted" (Leader decision within ADR-002 on
  2026-10-11; reviewer asks for an owner source so it can be a rule).

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included (TSK-002 round 1: a shortened relay produced a
  false finding).
- Check a task's scope against the code merged before it starts (TSK-003/004 scopes named `formats/`, TSK-002 built
  `crates/core/src/<format>/`).
