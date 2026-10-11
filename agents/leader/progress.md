# Leader progress (resume point)

## Now
- 2026-10-11: workflow set up (ADR-001). REQ-001 and ADR-001..008 approved ("approved, go ahead").
- 2026-10-11: librarian seed batch running (sources: REQ-001, ADR-001..008, docs/, rules).
- 2026-10-11: v0.1 plan + TSK-001..004 (milestone 1) drafted, waiting for the owner's approval of the plan and its
  dependency list.

## Dispatching note
`.claude/agents/*.md` load only in a session started after they were created. Until then, dispatch a
`general-purpose` agent (librarian/tester: model sonnet; reviewer: opus) told to read and follow its role file.

## Next
1. Librarian seed batch report → relay rule proposals and flags to the owner.
2. Owner approves v0.1 plan → set `approved_by` on the plan and TSK-001..004.
3. Librarian references batch for TSK-001..004; then dispatch TSK-001 (wave 1).

## Open with the owner
- Approval of the v0.1 plan and its dependency list.
