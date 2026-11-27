# closed-stdout-reading-commands
Proposed by: problem-solver, task `v0.8-closed-stdout` (2026-11-27).

Proposed: decide whether reading commands (`templates`, `status`, `diff`, `show`) should also exit 1 when stdout was closed at the start. Today they exit 0 with their result lost, and `Output::ensure_open()` could serve them too.
