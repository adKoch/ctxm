# status-r2-nits
Proposed by: inspector, task `REQ-010-3F-library-status-core` (inspection r2, 2026-11-27; placed by main).

- `release_plan/changed.rs:93-108` `pins_in`: one link without a version that the release also left without a version
  makes the whole result `None`, so the template is reported `Edited` though its owner changed nothing (e.g. a link to
  `ghost`, or a template added after the release). Leave such a link as written instead.
- `status/unreadable.rs:17`: the `InvalidVariable` arm has no test, nor an invalid `template.toml` at the latest release.
