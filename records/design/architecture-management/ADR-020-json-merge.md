---
id: ADR-020
title: JSON merge — objects by key, arrays by union, per-key update and unapply
status: accepted
date: 2026-11-09
requirement: REQ-005
supersedes:
approved_by: adam koc (chat, 2026-11-09 — "Two types, as TOML (Recommended)"; plan "Approved")
---

# ADR-020: JSON merge

## Context
`.claude/settings.json` and `.mcp.json` are the Claude Code files that most need merging (REQ-005 §1.1). ADR-006
listed JSON as "later" with "deep merge; arrays by union, append or replace". The owner chose union for arrays
(REQ-005 §2.1).

## Decision
1. **Format:** a target ending in `.json` (letter case ignored) gets the JSON handler. Plain JSON only; `.jsonc` and
   YAML are not in 0.5 (REQ-005 §2a).
2. **Merge, on apply:** objects merge by key, all the way down. An array takes the fragment's entries that are not
   already in it (equal as JSON values), appended in the fragment's order; nothing is removed.
3. **A key in both with different non-object values** (owner, 2026-11-09): two merge types, as for TOML (ADR-011):
   `json-merge` (the project's value stays; the default for `.json`) and `json-override` (the template's value
   wins). Arrays take union in both.
4. **Layout:** the written file keeps the existing file's key order and indentation; new keys go after the existing
   ones at their level, in the fragment's order. Invalid JSON on either side leaves the file unchanged with a warning,
   as invalid TOML does (TSK-007).
5. **Update:** a 3-way merge per key and per array entry: a key or entry changed on one side takes that side; the
   same key changed differently on both sides is a conflict, written with ctxm's conflict markers and resolved with
   `ctxm resolve`, as for other formats.
6. **Unapply:** the template's keys and array entries come out; the project's own keys and entries, and its local
   edits, stay.
7. Golden vectors in `tests/vectors/json/` for every merge type, update and unapply case.

## Consequences
- A JSON parser that keeps key order and layout is a new dependency, weighed by the reviewer (ADR-012).
- A conflict leaves a `.json` file that is not valid JSON until resolved; the markers say where.
- Duplicate keys in one object are not merged; such a file is treated as invalid (open to the reviewer if the
  parser cannot tell).

## Owner's words
- "Union (Recommended)": "Add the template's entries that are missing, no duplicates. Fits permissions.allow lists."
  (2026-11-09)
- "Two types, as TOML (Recommended)": "json-merge keeps the project's value (default for .json); json-override lets
  the template's win. Arrays take union in both." (2026-11-09)

## Amendment 1 (2026-11-10, release 0.5.1)
- **Rule:** on update (§5), an array entry that the project replaced with one value and the template replaced with
  a different one is a conflict, as a key changed on both sides is. Both sides replacing it with the same value is
  clean. Entries are still compared as whole JSON values, with no identity key. Apply (§2) and one-sided changes are
  unchanged.
- **Why:** the owner's install smoke test of v0.5.0. Both sides changed one Stop hook (`echo mine` and `echo theirs`),
  and union kept both entries with no conflict, so both commands would run.
- **Owner's words:** "Fix in 0.5.1" (2026-11-10), on proposed/json-array-entry-edited-both-sides.md.
- **Task:** TSK-125.
