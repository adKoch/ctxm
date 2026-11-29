---
covers: [crates/core/src/json/**, agents/librarian/probes/json-random-triple/**]
reviewed: 2026-11-10
---
# The JSON random-triple probe

Random base, ours and theirs through the JSON update and unapply; it found what single cases missed
(`../formats/json-probes.md` holds the combine shapes; TSK-105, TSK-106, TSK-107, TSK-113, TSK-115). Probe crate recipe:
`../../../development/git-work/worktrees.md`. The source is `agents/librarian/probes/json-random-triple/`
(`Cargo.toml`, `src/main.rs`; args: seed, count): copy it to `ctxm/tmp/<task-name>/probe/` and keep the path to
`ctxm-core`. Variants and their findings: `variants.md`.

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

## Entries replaced on both sides (ADR-020 amendment 1, TSK-130)
The update rule is `../../../core/formats/json/update/README.md`. A union-only reference counts an entry both sides
replaced differently as clean, so it cannot see a wrong clean result there; the source in `agents/` knows the rule
since TSK-130.
- Reference: before the union, `replaced_differently` finds per base entry what each side put in its place (its own
  longest-common-subsequence diff, by value) and returns a conflict when neither side's new entries are all among the
  other's. It prints `replaced_differently=` (triples that reached it; a lower bound).
- Mutations: an array value may get one entry replaced in place (`replace_entry`, values `u0`-`u2`, so the two sides
  sometimes agree), besides dropping the first entry or appending one. About 170 triples in 50,000 hit the rule.
- 4 × 50,000 triples on main (TSK-129 merged): 0 wrong and 0 silent clean (a run takes seconds once built; the first
  release build takes about a minute). Against the core from before TSK-125 the same run gives 146 silent clean in
  50,000, so the probe sees the bug.
- It checks clean results only: a conflict too many (the pre-TSK-129 core conflicted on `["a","X"]` against
  `["a","X","Y"]`) does not show; the unit tests and vectors cover that.
