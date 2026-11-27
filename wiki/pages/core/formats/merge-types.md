---
covers: [crates/core/src/words.rs, crates/core/src/handler.rs, crates/core/src/merge_type.rs, crates/core/src/apply/format.rs, crates/core/src/apply/targets.rs, crates/core/src/library/author/supported.rs, crates/core/src/library/author/format_default.rs]
reviewed: 2026-11-27
---
# Which handler supports which merge type

Each handler's `combine` offers a subset of the eleven merge types (ADR-011, ADR-020), and
`check_merge_type` is the one rule that refuses the rest, for an apply and for a template save.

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
- The contract stub does not repeat the rule: `../../server/template-editor/stub.md`.

## A third caller: the format default
The table's last column is `apply/format.rs::default_merge_type`. An apply uses it for any target whose entry
sets none (`apply/targets.rs`); `library/author/format_default.rs::AuthoredFile::format_merge_type` writes it into
each entry of a folder `template add` (REQ-005 §2.3, TSK-109). A change to a format's default changes both what an
apply merges and what a folder add stores.

## Where a new merge type or warning word is repeated
A new word in `crates/core/src/words.rs` or `merge_type.rs` also appears in `docs/api/openapi.yaml` (the `MergeType`
and `Warning` enums), `docs/cli.md` (the porcelain table, `template add --merge-type`), `web/src/lib/api/types.ts`,
`project-types.ts`, `web/src/lib/template-editor/draft.ts` (`MERGE_TYPES`) and `web/stub/author-checks.ts`
(`MERGE_TYPES`). `web/tests/template-editor-json.test.ts` pins the contract enums equal to the client types, the editor
list and the stub list; the help text in `crates/cli/src/commands/template/arguments.rs` ("such as ...") is not pinned. To find the places:
`grep -rln toml-override` or `fragment-invalid-toml` outside `records/`. No web code maps a warning word to a sentence,
so a new warning needs no UI text.
