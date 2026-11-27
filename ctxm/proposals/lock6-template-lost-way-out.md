# lock6-template-lost-way-out
Proposed by: problem-solver, task `REQ-011-T2-unapply-refusals` (fix item, 2026-11-27).

Proposed: decide whether a project locked by 0.7 whose template is lost for good (no copy in any library) needs its own way out: unapply taking a draft's `[values]` when the lock keeps no default, an `unapply --var`, or reading the defaults at the lock's pinned commit. Each changes what unapply reads or keeps, so it is the owner's decision; today the only way out is to recreate the template.
