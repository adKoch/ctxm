# Proposal: what unapply --template says for a file a staying template holds
From: inspector, task REQ-009-1L-kept-unmanaged-one-path round 2 (2026-11-22). For the owner (wording, a behaviour).

Proposed: decide what `unapply --template`'s review says for a file a template that stays holds. Why: it is now a bare `keep` line while `update` says "no longer in the template: kept as it is (edited or deleted here)" and the draft's apply gives a reason for the same file, and a unit test pins the silence.

Also (no behaviour change, for a later item): let `kept_unmanaged`'s callers share one way to ask "does the history after the plan name this file" (three copies of the expression, two same-shaped structs).
