# Proposal: the audit's printed date from the data, not the lock
From: foundation-worker, task REQ-012-1B-flake-audit-chromium (2026-11-20). For the owner.

Proposed: owner to say whether the audit's printed date should come from the data itself (for example the newest advisory's `modified`) and not from the lock's `lastModified`. Why: P9 (a hand-edited date in the lock changed the exported day; only the hash binds the content).
