# Render errors name a draft path that no longer exists
Proposed by: foundation-worker, task REQ-011-2C-own-part-defaults (2026-11-22)

Proposed: the render error for an own part names `.ctxm/draft/own/<target>`, a path that does not exist once the draft is applied (the content is in `.ctxm/own/`); it comes from `own_fragment_path` in `flatten_with_own` and `unapply/own.rs`.
