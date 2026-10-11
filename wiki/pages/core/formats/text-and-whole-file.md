---
covers: [crates/core/**, tests/vectors/**]
reviewed: 2026-10-11
---
# Plain text and whole-file handlers

Approved design (ADR-006); built in `crates/core` (`text/`, `whole_file/`).

## Plain text (`TextHandler`)
Block append and prepend, `replace`, `skip-if-exists`. `TextHandler::skipping_duplicate_lines()` drops fragment lines
that already exist in the file (blank lines are always kept); the rest keep the fragment's order. A missing final
line break in the first block is added when something follows it.
- **Rule (ADR-003):** with no strategy set and an existing target, the file is unchanged and a warning names it.

## Whole file (`WholeFileHandler`)
For binary or unknown types. Only `replace` or `skip-if-exists`; `append` and `prepend` return
`HandlerError::UnsupportedStrategy`.
- **Rule (ADR-006):** whole-file handling offers `replace` or `skip-if-exists` only.
- **Rule (ADR-003):** with no strategy set, a target of unknown type is skipped with a warning.

Content is `&str`: the core does no IO, so an adapter decides what is text. `skip-if-exists` and the no-strategy case
return the existing content plus a `Warning` (`SkippedExisting`, `SkippedWithoutStrategy`).

## Update merge
The `FormatHandler::merge(base, ours, theirs)` default is a line-based 3-way merge (`diffy`) and returns
`MergeOutcome::Clean` or `Conflicted`; a conflict carries diff3-style markers (`<<<<<<< ours`, `||||||| original`,
`=======`, `>>>>>>> theirs`) so both sides and the base stay visible. Markdown and TOML override `merge` to merge
their own unit.

Golden vectors: `tests/vectors/text/` and `tests/vectors/whole-file/` (ADR-006).
