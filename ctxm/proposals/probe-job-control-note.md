# Proposal: probes that signal background jobs enable job control
From: problem-solver, task REQ-012-1C-audit-script round 2 (2026-11-21). For a librarian batch.

Proposed: a short note in `wiki/pages/development/scripts.md` that a probe sending a signal to a background job must enable job control (`set -m`), why: non-interactive bash starts background jobs with INT ignored, so my first "Ctrl-C" probe silently tested nothing.
