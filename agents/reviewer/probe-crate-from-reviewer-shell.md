# Probe crate from the reviewer's shell (TSK-005 review)

- A probe crate in `<worktree>/agents/reviewer/tmp-task/probe/` with `[workspace]`, a copy of `Cargo.lock` and
  `ctxm-core = { path = "../../../../crates/core" }` runs with
  `nix develop <worktree> --command env CARGO_TARGET_DIR=$PWD/target cargo run --offline -q` from inside the probe.
  Its own target dir keeps the worktree's build cache untouched. Took under a minute.
- Edge shapes worth probing on any Markdown handler change: a CRLF file with an LF fragment, a BOM before the first
  heading, a last section without a final line break, a fragment's level-1 section (it spans the whole document).
