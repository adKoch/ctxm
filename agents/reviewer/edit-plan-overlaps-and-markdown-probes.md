# Edit plans must reject overlapping edits

Found in TSK-003 review (2026-10-11). The Markdown `section-merge` plans edits (insert at, replace range) against the
untouched text and applies them in one pass sorted by start. If an insert or replace lands inside an earlier replace
range, the cursor moves backwards and text the replace removed is written again (verified with a probe crate). Ask
for a guard (skip or reject edits inside a replaced range) whenever a change applies offset-based edits in one pass.
Candidate home: wiki/pages/core/formats/README.md (handler rules) or markdown.md.

# Markdown shapes worth probing

A probe crate in `agents/reviewer/tmp-task/probe/` (own `[workspace]`, copied `Cargo.lock`, `cargo run --offline` in
`nix develop`) runs `MarkdownHandler` over case folders quickly. Shapes that found issues: a fragment subsection
before its parent, a replace marker inside a code fence, a UTF-8 BOM before the first heading, CRLF files, fragment
front matter. Shapes that were handled: setext, trailing `#`s, headings in quotes/HTML comments/indented code,
duplicate headings, files without a final newline.
Candidate home: wiki/pages/testing/golden-vectors.md (cases worth having for Markdown).

# Checking a hand-merged Cargo.lock

Found in TSK-003 review round 2 (2026-10-11). Inside `nix develop`: `cargo metadata --locked --offline` and
`cargo build --locked --offline` fail if the lock would need rewriting; compare `sha1sum Cargo.lock` before and after
and compare the new entries' versions and checksums with the branch's own lock (`git show <ref>:Cargo.lock`).
Candidate home: wiki/pages/development/rust-workspace.md (merging parallel tasks).
