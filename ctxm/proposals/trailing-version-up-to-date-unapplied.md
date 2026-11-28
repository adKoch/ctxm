# Trailing version field on `up-to-date` and `unapplied`
Proposed by inspector, task `REQ-010-4H-project-status-cli` (round 1): "give `up-to-date` and `unapplied` the same
trailing version field `applied` gained. Why: a script reading `update` or `unapply` porcelain cannot tell a
template's version from those records, while `applied` now says it; this would be a new request, not a fix."
Main: after 0.8, a draft request set for the owner (RC report).
