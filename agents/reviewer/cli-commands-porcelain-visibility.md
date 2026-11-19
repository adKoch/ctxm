# CLI: commands and porcelain cannot share a private helper without porcelain.rs

- `crates/cli/src/commands.rs` declares `mod status;` (private) and `porcelain.rs` declares `mod draft;` with an
  explicit `pub use draft::{...}` list. So a helper in `commands/status.rs` is unreachable from `porcelain/**`, and a
  new `pub fn` in `porcelain/draft.rs` is unreachable from `commands/**` unless `porcelain.rs` is in scope.
- When a task's scope lists `porcelain/draft.rs` but not `porcelain.rs`, expect a duplicated one-line predicate and a
  proposed correction (seen in TSK-172: `kept_unmanaged`). Librarian/Leader: include `crates/cli/src/porcelain.rs` in
  the scope when a task adds a rule both plain text and porcelain need.
- `PreviewFile::managed` is computed in the core (`draft/preview.rs::preview_files`) from `UpdatePlan::history()`;
  the CLI's apply review of the draft recomputes the same `history.file(path).is_some()`, as `UpdatePlan` has no
  per-file "managed after" query.
