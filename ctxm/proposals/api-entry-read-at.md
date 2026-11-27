# The API and web UI show where a versioned entry is read
Proposed by: inspector, task REQ-010-3J on 3D (2026-11-27)

Proposed: the server's `getFragment` (`crates/server/src/api/fragment.rs:45`) and the preview reply (`crates/server/src/api/library.rs:169`, `PreviewEntry` has no version or commit) let the web UI show today's content for an entry a versioned link brought. The item that brings versions to the API/UI should carry where each entry is read, with a contract version bump. Why: 3D's guarantee stops at the core.
