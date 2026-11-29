---
covers: [crates/core/src/apply/attribution.rs, crates/core/src/apply/targets.rs, crates/core/src/apply/plan.rs, crates/core/src/update/files.rs]
reviewed: 2026-11-18
---
# Line marks: where each line of a planned file comes from

Built in TSK-159 (REQ-009 §2.4, §2.5; ADR-022 §5). The CLI, the API and the web UI show the same marks (TSK-161–163).
A draft's preview marks the files of an update-style plan (TSK-160, `../../ctxm-folder/draft-preview.md`).

## What a plan says
`ApplyPlan::marks(path)` gives one `LineMark` per line of that file's planned `content` (lines split after `\n`; a
last line without one counts), or `None` for a path the plan does not touch. `PlannedFile` has no marks field: the
CLI builds `PlannedFile` literals in its tests, so a new field would break them (`FileMarks` holds path and lines).
- `LineMark::Existing`: the line was in the file before the apply.
- `LineMark::Layer(source)`: a fragment put it there. `source` is the `FlatEntry::source`
  (`../../../library/templates/flattening.md`): the template's real name, a linked template's own name, or `OWN_LAYER`
  (`.`) for the project's own layer; `LineMark::is_own` asks.

Marks are not hashed into the plan identifier (`identifier.md`) and change no content, file or history.

## How they are worked out
Around the handlers, not inside them (`apply/targets.rs`, `apply/attribution.rs`), so every merge type is marked
the same way and no handler changed:
1. A file on disk starts with every line `Existing`; a file the apply creates takes its first fragment, every line
   that fragment's.
2. After each fragment that took effect, the content before and after are aligned line by line (`diffy`, unlimited
   context, `../../../formats/pitfalls/handler-pitfalls.md`). A line in both keeps its mark; an inserted line gets the
   fragment's; a deleted line drops its mark.
3. A fragment with merge type `replace` makes every line its own, even a line the file already had.
4. A fragment that warned (skipped, unreadable input) left the content as it was: the marks stay.

Lines are compared without their line break, a trailing `,`, and the leading byte-order mark of the first line. So a
handler that adds a missing final break, writes the file's line-break style, puts a fragment after the file's BOM or
adds the comma before a new JSON member leaves the file's line its earlier mark.

## Limits to know
- A whole-file reset of the marks happens only for an entry with an explicit `merge_type = replace`; a default merge
  type never resets them.
- The marks follow lines, not meaning: a line a later fragment rewrites (a `toml-override` value, a
  `markdown-replace` line) is the later fragment's; an identical line it rewrites keeps the earlier mark.
- A mark names the entry's `source`, the template whose settings won: a linking template that only overrides the
  settings of a linked template's entry (same fragment and target) marks that fragment's lines as its own.
- The alignment can pair a blank line of a new section with an existing blank line; that blank line keeps the
  earlier mark.
- An update's `targets::combine` onto the stored base marks base lines `Existing`; after the 3-way merge with the
  file on disk the merged lines are aligned the same way, a line the combined content lacks being `Existing`
  (`MarkedLines::after_merge`, TSK-160). Every plan works them out (`update/files.rs`, `Decided`); only a draft's
  preview shows them so far, as `UpdatePlan` has no marks.

Tests: `crates/core/src/apply/tests/attribution.rs` (plans) and `attribution_merge_types.rs` (one per merge type,
combined straight onto a target).
