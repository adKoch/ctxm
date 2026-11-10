---
covers: [crates/core/src/text/**, crates/core/src/markdown/**, crates/core/src/toml/**, crates/core/src/json/**, tests/vectors/**]
reviewed: 2026-11-10
---
# Handler pitfalls

What reviews of the text, Markdown and TOML handlers found. Each item is a way a handler broke the ADR-006 rule that
an apply changes only what it must.

## Line endings and BOM
- Count `\r\n` as a line ending in every handler. A handler that writes new lines uses the file's ending, and an
  unrelated line must not change its ending. Text and Markdown share `crates/core/src/line_ending.rs`: detect the
  file's style (first line break) and write the fragment in it before inserting; a separator is not enough, since a
  fragment's own lines carry its style.
- Comparing lines from two sources: `str::lines()` strips `\r\n`, but `split_inclusive('\n')` followed by
  `trim_end_matches('\n')` leaves the `\r`, so the same line of a CRLF file and an LF fragment differs. Normalize both
  the same way before comparing.
- A UTF-8 BOM (`\u{feff}`) at the start of a file stays first and is not part of the first line's text or title.

## Offset-based edit plans
Skip an edit inside a replaced range, compose each edit against the output before it: `edit-plan-pitfalls.md`.

## Edge shapes every handler must survive
The inputs to try, from CRLF and BOM files to TOML dotted keys: `edge-shapes.md`.

## `diffy` 0.4
- A full line alignment of two texts (every line as context, insert or delete): `DiffOptions::new()
  .set_context_len(usize::MAX).create_patch(old, new)` gives one hunk listing every line, or no hunk when nothing
  changed; unlimited context does not overflow (TSK-050, `crates/core/src/toml/line_ending.rs`).
- With no context lines, `HunkRange` starts are 1-based except an empty range, which names the line it follows
  (`../markdown/restore.md`).
- A 3-way line merge can align a rewritten block as new lines plus a deletion that both sides made, and then come out
  clean with the other side's deletion dropped (TSK-107). Pure-line form: base `x ] A P }`, ours `H A1 P1 ] }`,
  theirs `x ] }` merges clean to ours. A handler that falls back to `merge_lines` after finding a conflict of its own
  must not return that clean result: JSON and TOML make the whole file a conflict (`../json/update/conflicts.md`,
  TSK-115; `../toml/update.md`, TSK-119). TOML form: base `a = []` `env = 2`, ours `env = 2` `[a]`, theirs `env = 2`
  merges clean to ours.

## `toml_edit` 0.22
- `DocumentMut::parse` then `to_string()` writes every line ending as `\n`; the handler restores the file's ending
  itself (`crates/core/src/toml/line_ending.rs`).
- In a dotted table (`a.b = 1`, `serde.workspace = true`) the key the merge sees is only the last segment. Build
  conflict text and messages from the full path.
- `Item::to_string()` of a table renders its body (`k = 2`) and of an array of tables an inline array. Neither is a
  `key = value` line, so a conflict on them uses the line-based merge.
- A dotted or implicit `Table` with no keys writes nothing: a document keeps it only as `[header]`
  (`set_dotted(false)`, `set_implicit(false)`). The TOML update does this for a table its merge emptied (TSK-122).
