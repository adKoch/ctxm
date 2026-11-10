---
covers: [crates/core/src/merge/**, crates/core/src/toml/line_ending.rs, crates/core/src/json/update/**, crates/core/src/markdown/update.rs]
reviewed: 2026-11-10
---
# Marker line endings per handler

Where a handler writes conflict blocks itself instead of `merge::merge_lines`, the markers still end in the file's
line ending (`conflict-markers.md`, ADR-006).

- TOML's per-key block writes its lines with `\n`; `toml/line_ending.rs` then gives every line it did not keep from
  ours, markers included, the file's line ending (`../toml/README.md`). The block's ours line matches ours' own line, so
  it keeps that line's ending, like a side's text in `merge_lines`.
- JSON's per-key block (`../json/update/conflicts.md`) keeps the member's own lines from ours byte for byte; markers and
  the other two versions take the file's line ending (`merge::line_ending_of`); a member always ends in a break.
- JSON's whole-file conflict, when a conflict found per key cannot be marked (`json/update/fallback.rs`): the three
  whole texts, ours, original, theirs, each followed by its marker; a side without a final break gets the file's
  line ending (`line_ending_of` ours) before the next marker, and ours stays byte for byte.
- Markdown merges section by section, and a section may hold no line break (a last section of only its heading), so
  `markdown/update.rs` passes the whole file's style to `merge::merge_lines_in`; `merge_lines` takes it from ours.
