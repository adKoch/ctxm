# DraftPlan::library_changed compares with the draft's commit (TSK-170 review, 2026-11-19)
- `DraftPlan::library_changed()` is `draft_commit != commit`: "moved since the draft was made", not "since it was
  shown". A draft made at c1 and shown at c2 keeps saying the library moved on every later stale `--yes`, even when
  only a project file changed. Read refusal wording against that.
- `commands/draft/printed` is a private module: CLI code outside `draft/` cannot reuse `printed::OWN` without a
  visibility edit in `commands/draft.rs`.
