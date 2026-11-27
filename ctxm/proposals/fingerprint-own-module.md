# fingerprint-own-module
Proposed by: foundation-worker, task `REQ-010-3E-release-plan` (submission, 2026-11-27).

Proposed: move `Fingerprint` from `apply/identity.rs` to a module of its own (`crate::identity`), because the library, update, unapply, resolve and now the release plan all use it and the library should not reach into `apply` for it.
