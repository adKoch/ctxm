---
covers: [crates/core/src/json/**, tests/vectors/json/**]
reviewed: 2026-11-10
---
# JSON random-triple probe

Random base, ours and theirs through the JSON update and unapply; it found what single cases missed
(`json-probes.md` holds the combine shapes; TSK-105, TSK-106, TSK-107, TSK-113, TSK-115). Probe crate recipe:
`../../development/working-in-worktrees.md`. The source is `agents/librarian/probes/json-random-triple/`
(`Cargo.toml`, `src/main.rs`; args: seed, count): copy it to `agents/<role>/tmp-task/probe/` and keep the path to
`ctxm-core`.

## The probe
Triples in several styles (2-space, tab, CRLF, compact, BOM), compared with a `serde_json` reference 3-way (objects
per key; arrays drop what only the base had and append what only theirs has; `serde_json` is in `Cargo.lock`,
offline). For an unapply the render is `JsonHandler::combine` of an original and a fragment, ours the render with 1-3
user edits (add, delete, change a scalar, shuffle an object), theirs the original. 20,000 to 100,000 triples take
about a minute (release build). Compare a clean result's value with the reference; tell the per-key path from the
fallback by comparing with `merge::merge_lines`. Only clean results matter for an unapply: a conflict is
`Keep(Conflict)` and writes nothing.
- "Keep one side gives valid JSON": strip the markers keeping each of the three sections and parse each. Taking the
  ours section equal to the file is not an invariant (other clean changes land outside the block): not data loss.
- Shapes that found something: a removed or doubly added key that is the file's last member (an empty side leaves a
  dangling comma); keys the user reordered and the template removed (handled per key since round 2). Comma-first
  (`"a": 1\n  , "b": 2`) and comma-on-its-own-line layouts broke "every section is valid" until TSK-113.

## A mixed indent per side (TSK-115 review)
Each side gets its own indent (2 spaces, 4 spaces, tab) and nested values are inline 1 time in 3, so many triples fall
back to the line merge; keys from a set of 6, so deletes, re-adds and reorders collide. 50,000 triples take about
20 s in release.
- The wrong clean result was a per-key conflict that cannot be marked, merged clean by lines (a key ours deleted and
  theirs changed): 1 in 51,000 with one style per triple, about 2 in 50,000 with mixed indents. TSK-115 fixed it: 0 in
  200,000. Kept as the vectors `update-unmarkable-conflict-is-a-whole-file-conflict` and
  `unapply-unmarkable-conflict-keeps-the-file` in `tests/vectors/json/`; the pure-line form is in
  `../../core/formats/pitfalls/handler-pitfalls.md` (`diffy` 0.4).
- Pitfall: a "whole file conflict" shape check also matches `diffy`'s own output when every line differs (different
  indents), about 3.6% of triples before and after the fix; compare with `merge::merge_lines` instead.
- `fallback_ours_differs` (ours section of a conflicted line merge differs from the file) is not data loss.

## Layout sweep and number equality (TSK-113)
- Layout sweep: keys a/m/z, each absent or one of 3 values on base, ours and theirs; base and ours each in
  comma-at-end, comma-first and comma-on-own-line style; LF and CRLF (316,368 triples). Every conflicted result gave
  valid JSON for each section, and every conflict in an ours file with comma-first or own-line commas equalled
  `merge::merge_lines`. Count a layout as unusual only when ours has a comma: a one-key file has none.
- Number equality without `same_value`: `merge("[]", "[x]", "[y]")` is clean and keeps one entry exactly when x
  equals y. 20,000 random exponents up to 1e30 with shifted mantissas, fractions, `E+000..` padding and zeros: no
  mismatch.
