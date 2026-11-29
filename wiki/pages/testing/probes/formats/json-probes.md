---
covers: [crates/core/src/json/**, tests/vectors/json/**]
reviewed: 2026-11-10
---
# Probing the JSON handler

Shapes that found what single cases missed in the JSON combine (`../../../core/formats/json/README.md`; TSK-105,
TSK-106, TSK-113). Update and unapply: `json-triple-probes/`. Probe crate recipe:
`../../../development/git-work/worktrees.md`.

## Combine (`JsonHandler::combine`, each case under `json-merge` and `json-override`)
- An override of the last member plus an added key (a replace and an insertion meet at one offset).
- Object, scalar and array clashes; a root of another kind (an override replaces the whole file).
- Empty `{}` and `[]` nested in a spread file and as the root; a one-line file with a spread fragment.
- The closing bracket on the last entry's line; the first entry on the `{` line; tabs; trailing spaces after the last
  entry; a CRLF file with a multi-line override; mixed endings (new lines take the first break).
- A BOM-only fragment, a BOM plus a whitespace-only file; duplicate keys through escapes (`"a"`, `"a"`).
- Nesting 128 (valid) and 129 (invalid); a huge exponent (`1e99999999999999999999` and `...98` differ; TSK-113 fixed the
  saturation).
- A bad existing file or fragment with None, `replace`, `skip-if-exists` and `append`.

## Update and unapply
Random-triple probe, layout sweep and number equality: `json-triple-probes/`.
