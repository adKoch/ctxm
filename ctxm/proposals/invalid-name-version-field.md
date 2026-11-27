# InvalidName says what was read as the version
Proposed by: foundation-worker, task REQ-010-3D-follow-versions (2026-11-27)

Proposed: give `LibraryError::InvalidName` an optional `version` field, so that a bare `TemplateReference::parse` refusal says what was read as the version (the rest of 3A note 4). It needs `version: None` added in `crates/server/src/api/template.rs:71`, `library/paths.rs` and `flatten.rs`, plus the existing test literal at `library/tests/linking.rs:132`. It fits 4E/4F, which print the CLI messages for `<name>@<version>` arguments.
