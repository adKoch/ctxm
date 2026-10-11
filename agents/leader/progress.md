# Leader progress (resume point)

## Now (2026-10-11)
- Remote github.com/adKoch/ctxm (private, ADR-010); push after each merge.
- Milestone 1 done (TSK-001..004, milestone test passed).
- Milestone 2 merged so far: TSK-005 (merge types), TSK-009 (binary vectors), TSK-008 (front matter + markdown test
  split), TSK-010 (library model, 3 review rounds).
- In flight: TSK-006 (line endings, review round 1 → worker fixing), TSK-007 (invalid content, review round 1 →
  worker fixing, scope extended to toml/tests/**), TSK-011 (rendering, worker), TSK-012 (git adapter, worker).
- Next to write: TSK-022 (join by copy, after TSK-012). Then milestone 2 test + librarian maintenance batch.
- Inbox: proposed/markdown-after-line-twice.md (correction), proposed/markdown-merge-blank-lines-at-file-edges.md
  (check whether behaviour changes → owner).

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus; worker: inherit, worktree) told to read and
follow its role file. Relay submissions verbatim. Pair concurrent tasks only when their files don't overlap; name
shared registration lines in both items; the second to merge brings main in.

## Open with the owner
- (none)

## Lessons
- Relay submissions to the reviewer verbatim, `Wiki:` lines included.
- Check a task's scope against the code merged before it starts.
- Test files near the 200-line limit block parallel tasks: split them first (TSK-008 did this for Markdown).
- Reviewers' probe crates find what vectors miss; keep asking for edge-case probes on data-safety code.
- Commit agents' uncommitted notes in the main checkout before any `git merge` there: `git merge --abort` reset the
  reviewer's tracked note update (TSK-006 round 2, 2026-10-11). And check `git merge-tree` for conflicts before
  merging a task branch; a conflict goes back to the worker.
