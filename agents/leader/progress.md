# Leader progress (resume point)

## Now
- 2026-10-11: TSK-001 completed (309db45), TSK-002 completed (b0d35e0). Remote github.com/adKoch/ctxm (private,
  ADR-010); push after each merge.
- 2026-10-11: wave 3 running in parallel: TSK-003 (Markdown) and TSK-004 (TOML), each in its own worktree. Shared
  registration lines declared in both items; the second to merge brings main in first.

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus; worker: inherit, worktree) told to read and
follow its role file.

## Next
1. TSK-003 / TSK-004 submissions → reviewer each → merge (second one: bring main in, re-review if it conflicted).
2. Milestone 1 merged → tester milestone test (scenarios of TSK-001..004); librarian maintenance batch (notes in
   agents/reviewer/, Wiki: missing lines: CRLF handling, worktree shell friction, clippy/rule 4).
3. Triage `proposed/` at the milestone: crlf-append-mixed-line-endings, vector-harness-binary-cases.
4. Write milestone 2 task items (TSK-005..007). TSK-007 needs a C toolchain in the flake for vendored libgit2.

## Open with the owner
- General policy "transitive dependencies of an approved crate are accepted" (Leader decision within ADR-002 on
  2026-10-11; reviewer asks for an owner source so it can be a rule).

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included (TSK-002 round 1: a shortened relay produced a
  false finding).
- Check a task's scope against the code merged before it starts (TSK-003/004 scopes named `formats/`, TSK-002 built
  `crates/core/src/<format>/`).
