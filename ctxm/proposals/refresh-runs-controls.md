# Proposal: the refresh runs the audit controls before replacing flake.lock
From: foundation-worker, task REQ-012-1C-audit-script (2026-11-21).

Proposed: the refresh runs the audit's controls on the new data before it replaces `flake.lock`. Why: data that drops a control's advisory is installed today and refused only by the next audit.
