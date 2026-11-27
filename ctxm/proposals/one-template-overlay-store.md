# one-template-overlay-store
Proposed by: inspector, task `REQ-010-3E-release-plan` (inspection r1, 2026-11-27).

Proposed: one store type for "one template's text over a store" and one `toml_string`, shared by `copy/overlay.rs` and
`release_plan/{overlay,link_text}.rs`, because the release plan added a third copy of each and `copy/` is outside 3E's
scope.
