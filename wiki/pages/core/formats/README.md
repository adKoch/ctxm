---
covers: [crates/core/**, tests/vectors/**]
reviewed: 2026-11-09
---
# Format handlers

A format handler defines a file type's unit of merge and its smart operations (ADR-006). The type comes from the
extension and can be overridden per fragment. The handler interface is the core's main extension point; handlers stay
pluggable. The interface is `FormatHandler` in `crates/core/src/handler.rs`: `combine` by merge type (content is bytes)
and `merge` for a 3-way update, line-based by default; a format overrides `merge` to merge sections or keys.
`check_merge_type` asks `combine` whether the handler offers a merge type: the one rule an apply and a template save
use (`merge-types.md`). Plain text, whole-file, Markdown, TOML and JSON are built.
The line-based 3-way merge used on update is `diffy`, in the core (ADR-009).

- **Rule (ADR-006):** handlers preserve formatting and comments; an apply changes only what it must.
- **Rule (ADR-006):** every handler change comes with golden vectors (`../../testing/golden-vectors.md`).

| Item | What it covers |
|---|---|
| `markdown/` | Heading sections, `markdown-merge`, `markdown-replace`, spacing, update, restore, front matter |
| `toml/README.md` | Tables and keys, `toml-merge`, `toml-override` |
| `toml/update.md` | The TOML update: per key, comments kept, conflicts, the line-based fallback |
| `json/` | Objects by key, arrays by union, `json-merge`, `json-override`, layout kept; update and unapply per key and entry |
| `merge-types.md` | Which handler offers which merge type, and the one rule that refuses the others |
| `text-and-whole-file.md` | Plain text and whole-file handlers |
| `line-merge/README.md` | The default line-based 3-way merge of an update, the BOM kept first |
| `line-merge/conflict-markers.md` | The shape of a conflict `merge` writes, markers glued to a line |
| `line-merge/marker-line-endings.md` | How TOML, JSON and Markdown conflict blocks take the file's line ending |
| `handler-pitfalls.md` | Line endings, BOM, `diffy` alignment, `toml_edit` traps |
| `edit-plan-pitfalls.md` | Offset-based edit plans: overlapping edits, Markdown plan composition |
| `edge-shapes.md` | The inputs every handler must survive: CRLF, BOM, empty, front matter, headings, TOML keys |

Later: INI and properties (section/key), YAML and `.jsonc` (deep merge; arrays by union, append or replace).
Rust has no solid comment-preserving YAML parser, so those handlers will be custom (ADR-002).
