---
id: DEF-002
title: A full unapply leaves the empty folders the apply created
status: closed
task: TSK-034, TSK-036, TSK-044
found_by: milestone 3 test (tester), 2026-10-12
severity: minor
release: 0.1
---
## Incident (ISO/IEC/IEEE 29119-3)
- **Scenario violated:** "an unapply restores the originals" (nothing of ctxm left; REQ-001 §6 "unapply restores the
  original files").
- **Steps:**
  1. `ctxm library init`, then a template with the entry `target = ".claude/hooks/a.sh"`.
  2. `ctxm apply` in an empty project, answer y. This creates `.claude/hooks/a.sh`.
  3. `ctxm unapply`, answer y.
  4. List the project folder.
- **Expected:** the project is as before the apply. `.ctxm/`, the created file and the folders the apply created for
  it are gone.
- **Actual:** the exit code is 0 and the message is "Unapplied template t: nothing of ctxm is left in the project."
  But the empty `.claude/hooks/` folders remain. Seen also in manual runs (`p1/.claude/hooks`, `p3/.claude/hooks`).
- **Severity:** minor. No user data is lost.
- **Evidence:** the ignored test `a_full_unapply_leaves_no_empty_folder_the_apply_created`
  (`tests/e2e/tests/cli_journey.rs`) fails when run with `--include-ignored`: "left in the project: [.claude]".
  Remove its `#[ignore]` when this is fixed.

## Log
- 2026-10-12: filed by the Leader from the milestone 3 test report (tester), verbatim. Fix task TSK-045, defect round
  1/3.
- 2026-10-12: fixed by TSK-045 (merged after 2 review rounds); retest at the next milestone or the final test.
- 2026-10-13: retest at the milestone 4 test passed (e2e test un-ignored and passing; manual steps leave the project empty). Closed.
