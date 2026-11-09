---
covers: [crates/core/src/handler.rs, crates/core/src/merge_type.rs, crates/core/src/apply/format.rs, crates/core/src/apply/targets.rs, crates/core/src/library/author/supported.rs]
reviewed: 2026-11-09
---
# Which handler supports which merge type

Each handler's `combine` offers a subset of the eleven merge types (ADR-011, ADR-020), and `check_merge_type` is the one rule that
refuses the rest, for an apply and for a template save.

## The table
`apply/format.rs::handler_for` picks the handler: Markdown, TOML and JSON by extension (letter case ignored); any other
target is plain text when the existing file and the fragment are both UTF-8, whole-file otherwise.

| Handler | Merge types it offers | With no merge type |
|---|---|---|
| plain text | `append`, `prepend`, `append-unique`, `replace`, `skip-if-exists` | skipped with a warning |
| whole-file | `replace`, `skip-if-exists` | skipped with a warning |
| Markdown | `markdown-merge`, `markdown-replace`, `replace`, `skip-if-exists` | `markdown-merge` |
| TOML | `toml-merge`, `toml-override`, `replace`, `skip-if-exists` | `toml-merge` |
| JSON | `json-merge`, `json-override`, `replace`, `skip-if-exists` | `json-merge` |

Any other pair is `HandlerError::UnsupportedMergeType`, naming the target, the handler and the merge type.

## One rule, two callers
- **Rule (ADR-011):** a merge type its target's handler lacks is an error before anything is written.
- `FormatHandler::check_merge_type` combines the fragment with an empty file and drops the result. The core's
  `apply/targets.rs::check_supported` calls it for a new file (an existing one meets `combine` anyway) and
  `library/author/supported.rs` calls it for every own entry of a template save (`EntryProblem::UnsupportedMergeType`,
  `../library/writes/authoring.md`). A change to a handler's list changes both.
- Every handler's `combine` refuses only on `Some(other)`. A fragment with no merge type is never refused, which
  is why a check with `None` is skipped. A new handler must keep that.
- The contract stub does not repeat the rule: `../../server/template-editor-stub.md`.
