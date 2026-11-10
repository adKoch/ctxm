---
covers: [crates/core/src/json/**, tests/vectors/json/**]
reviewed: 2026-11-10
---
# Probing the JSON handler

Shapes and a random-triple probe that found what single cases missed in the combine, the update and the unapply
(`../../core/formats/json/README.md`; TSK-105, TSK-106, TSK-107). Probe crate recipe: `../../development/working-in-worktrees.md`.

## Combine (`JsonHandler::combine`, each case under `json-merge` and `json-override`)
- An override of the last member plus an added key (a replace and an insertion meet at one offset).
- Object, scalar and array clashes; a root of another kind (an override replaces the whole file).
- Empty `{}` and `[]` nested in a spread file and as the root; a one-line file with a spread fragment.
- The closing bracket on the last entry's line; the first entry on the `{` line; tabs; trailing spaces after the last
  entry; a CRLF file with a multi-line override; mixed endings (new lines take the first break).
- A BOM-only fragment, a BOM plus a whitespace-only file; duplicate keys through escapes (`"a"`, `"a"`).
- Nesting 128 (valid) and 129 (invalid); a huge exponent (`1e99999999999999999999` and `...98` differ; TSK-113 fixed the saturation).
- A bad existing file or fragment with None, `replace`, `skip-if-exists` and `append`.

## Update and unapply: a random-triple probe
Random base, ours and theirs in several styles (2-space, tab, CRLF, compact, BOM), compared with a `serde_json`
reference 3-way (objects per key; arrays drop what only the base had and append what only theirs has; `serde_json` is in
`Cargo.lock`, offline). For an unapply the render is `JsonHandler::combine` of an original and a fragment, ours the
render with 1-3 user edits (add, delete, change a scalar, shuffle an object), theirs the original. 20,000 to 100,000
triples take about a minute (release build). Compare a clean result's value with the reference; tell the per-key path
from the fallback by comparing with `merge::merge_lines`. Only clean results matter for an unapply: a conflict is
`Keep(Conflict)` and writes nothing.
- "Keep one side gives valid JSON": strip the markers keeping each of the three sections and parse each. Taking the ours
  section equal to the file is not an invariant (other clean changes land outside the block): not data loss.
- Shapes that found something: a removed or doubly added key that is the file's last member (an empty side leaves a
  dangling comma); keys the user reordered and the template removed (out-of-order removals, handled per key since
  round 2). Comma-first (`"a": 1\n  , "b": 2`) and comma-on-its-own-line layouts broke "every section is valid"
  until TSK-113; probe them with the layout sweep below.
- The one wrong clean result in 51,000 (a per-key conflict that cannot be marked falls back to `merge_lines`, which
  came out clean): `agents/reviewer/json-silent-clean-repro/` (`nB`, `nO`, `nT`), the fix is TSK-115. The pure-line
  form is in `../../core/formats/handler-pitfalls.md` (`diffy` 0.4).

## Layout sweep and number equality (TSK-113)
- Layout sweep: keys a/m/z, each absent or one of 3 values on base, ours and theirs; base and ours each in
  comma-at-end, comma-first and comma-on-own-line style; LF and CRLF (316,368 triples). Every conflicted result gave
  valid JSON for each of the three sections, and every conflict in an ours file with comma-first or own-line commas
  equalled `merge::merge_lines`. Count a layout as unusual only when ours has a comma: a one-key file has none, so
  its style changes nothing (false positives otherwise).
- Number equality without `same_value`: `merge("[]", "[x]", "[y]")` is clean and keeps one entry exactly when x
  equals y. 20,000 random exponents up to 1e30 with shifted mantissas, fractions, `E+000..` padding and zeros: no
  mismatch.
