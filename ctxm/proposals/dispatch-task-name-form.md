# agents-base: name the task in every dispatch
Proposed by: foundation-worker, task AD-REQ-009-A5-collector-tasks (2026-11-22)

Proposed: agents-base `CLAUDE.md` tells main to name the task in every dispatch as ``Task: `<task name>` ``, because the collector writes no run without it and only 91 of 743 real runs have it.

Owner approved (2026-11-27, "Yes, add the rule"); waits to be placed by planner as an AD-REQ-009 item.

Also proposed by inspector, task AD-REQ-009-B2 r1 (2026-11-27): main's prompts opened "Task: AD-REQ-009-B2 inspection of `…`", which A5's rule counts as unnamed; settle the prompt form before AD-C6. main: from 2026-11-27 its prompts open with ``Task: `<task name>` ``.
