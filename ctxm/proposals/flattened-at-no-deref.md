# flattened-at-no-deref

Proposed by: inspector, task REQ-010-4Ka-release-store-core (inspection r1).

Proposed: remove `Deref` from `FlattenedAt` and have `crates/cli/src/commands/templates.rs` read `.flattened`, in the next item that touches that file, because the deref only exists to keep the CLI compiling.
