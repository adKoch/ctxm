---
id: TSK-042
title: Markdown unapply takes the template's sections out, keeping the user's edits around them
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-042-markdown-unapply-sections
depends_on: [TSK-040, TSK-041]
scope: [crates/core/src/markdown/**, crates/core/src/unapply/**, crates/core/src/history/save.rs (the `original_flag` name only), tests/vectors/markdown/**, wiki/pages/core/formats/markdown/**, wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/original-flag.md, crates/core/tests/vectors/operations.rs (the `restore-markdown` operation only), crates/core/src/update/released.rs and crates/core/src/history/tests/update_save.rs (the save-side rename only), wiki/pages/development/golden-vectors.md (the operation list)]
wiki:
  - wiki/pages/core/history/write-refusals.md   # a write clears a bit only for an unapply restore
  - wiki/pages/core/history/update-and-unapply.md   # the unapply rule and the Markdown restore note
  - wiki/pages/core/formats/markdown/merge-and-replace.md   # how template sections are added or merged
  - wiki/pages/core/formats/conflict-markers.md   # the shape of a conflict the restore may write
  - wiki/pages/core/formats/handler-pitfalls.md   # CRLF, BOM, overlapping edits
  - wiki/pages/testing/golden-vectors.md   # vectors for the Markdown restore
rounds: { review: 2/3, defect: 0/3 }
found_by: [TSK-034 reviewer, TSK-040 reviewer]
approved_by: adam koc (ADR-016 decision 1, 2026-10-12)
---
## Must read
`[worker, reviewer, tester]`
- wiki/pages/core/history/plans/unapply-plan.md   # closest model: the restore merge and why Markdown falls back to lines
- wiki/pages/core/formats/markdown/update.md   # the per-section 3-way merge to reuse
- wiki/pages/core/history/plans/original-flag.md   # the executable flag recorded and restored; the three-way flag rule extends it
- wiki/pages/core/formats/markdown/README.md   # sections, headings, spacing

`[reviewer, tester]`
- wiki/pages/testing/probes/update-probes.md   # every branch keeps the user's original; held files

## Goal
An unapply of a Markdown file gives the user their original back with their own edits kept, also when an edit sits
right next to the template's part: the template's sections come out section by section instead of the whole file
falling back to a line merge (ADR-016 decision 1). An unapply also treats a change the user made to the executable
flag after the apply as a local edit (Leader decision on the TSK-040 review, REQ-001 P3).

## Acceptance criteria
```gherkin
Scenario: an edit next to the template's appended section survives
  Given a CLAUDE.md the user had, a template that appended a section to it, and a user edit on the line just before
    that section
  When the unapply is planned
  Then the template's section is gone, the user's edit is kept, the rest is the original byte for byte, and the
    file is restored, not kept as a conflict

Scenario: sections the template merged into the user's own sections
  Given a template that added lines into a section the user already had (markdown-merge), and user edits in that
    section and in others
  When the unapply is planned
  Then the template's lines come out, every user edit is kept, and a user edit that overlaps the template's own lines
    is kept as a conflict with the original held, as today

Scenario: the original's spacing, line endings and BOM come back
  Given originals with CRLF line endings, a BOM, no final newline, and blank lines between sections
  When the template's sections are taken out
  Then the restored file matches the original in each of these, apart from the user's own edits

Scenario: a flag the user changed after the apply is kept
  Given a plain original, a template that left it plain, and a user who later made it executable (or an executable
    original the user later made plain)
  When the unapply is planned
  Then the user's flag is kept; the recorded original flag is restored only when the file's flag is still what the
    apply left
```

## Constraints
- A merge behaviour change comes with golden vectors in `tests/vectors/markdown/`; every existing vector passes
  unchanged.
- The update's Markdown merge does not change; only the unapply's restore does.
- Nothing is lost: every branch either restores the original (with the user's edits) or keeps the file and holds the
  original (`update-probes.md`).
- Also from the TSK-040 review: `Release::Restore { original_flag }` and `unapply::OriginalFlag` share a name for two
  different things; the save side gets a name of its own.
- Dependencies per ADR-012.

## Out of scope
- The `unapply` command and the adapter clearing the bit (TSK-036); other formats' restore.

## Testing notes
In-memory projects applied (and updated) from `MemoryStore` libraries with typical CLAUDE.md templates; golden
vectors for each shape; check that every original is either restored or still stored.

## Release notes
Unapply keeps your edits next to a template's Markdown sections, and a flag you changed yourself.

## Log
- 2026-10-12: created by the Leader from ADR-016 decision 1 (outline). Milestone 3, wave 8.
- 2026-10-12: written in full by the Leader after TSK-040 merged; adds the three-way flag rule (Leader decision on the
  TSK-040 review) and the `original_flag` naming. Starts now in parallel with TSK-016 (no shared files).
- 2026-10-12: librarian recheck c8dfe07 set the final references. Dispatched to worker (worktree), wave 7.
- 2026-10-12: worker Exception (input-required) at 2a2952a: golden vectors need a new `restore-markdown` operation in
  the vector runner, and the save-side rename breaks two uses outside scope. Leader: option a — scope extended for
  those lines only (no overlap with TSK-044). Known limit accepted and to be documented: an apply makes a file
  executable and an update later writes it plain; the bit stays on disk and unapply treats it as the user's.
- 2026-10-12: submission 3db0e1c on top of 2a2952a (`MarkdownHandler::restore` with its own line merge; 8 vectors
  via a new `restore-markdown` operation; `Release::Restore { exact_flag }`). Leader: the field-rename line in
  wiki/pages/core/history/project-files.md (outside scope, description only) is accepted. Worker's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — the restore is a 3-way merge with base `rendered`, ours the disk, theirs the stored base; Markdown fell back to lines because the heading sets differ
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — the per-section merge lines sections up by heading path (`update::chunks`), which the restore reuses
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — `base_executable` is recorded at the first apply and kept by updates; `Release::Restore` with a recorded false clears the bit
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — sections are the heading and its own text; titles compare by level and collapsed whitespace
  Wiki: read wiki/pages/core/history/write-refusals.md, wiki/pages/testing/golden-vectors.md, wiki/pages/development/golden-vectors.md, wiki/pages/testing/probes/update-probes.md
  Wiki: created wiki/pages/core/formats/markdown/restore.md
  Wiki: updated wiki/pages/core/history/plans/unapply-plan.md, wiki/pages/core/history/plans/original-flag.md, wiki/pages/core/formats/markdown/README.md, wiki/pages/core/history/project-files.md, wiki/pages/development/golden-vectors.md
  Wiki: saved ~10 min (development/golden-vectors.md: the runner layout showed the operation gap before I wrote any vector)
  Wiki: cost ~5 min (diffy 0.4 `HunkRange` numbering with context 0; now recorded in restore.md)
- 2026-10-12: dispatched to reviewer, review round 1.
- 2026-10-12: review round 1: CHANGES REQUESTED (blocking: a heading edit moves a section's path, so the template's
  section can stay in the file while the outcome is a clean Restore that releases the original — a regression for a
  renamed top heading; non-blocking: an outdated doc comment in unapply/plan.rs; a moved template section stays, as
  before). Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — the restore is base `rendered`, ours the disk, theirs the stored base; a clean result releases the file and its copies, a conflict holds them
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — the update merges per section only when the heading paths match, otherwise it falls back to the whole text (the guard the restore lacks, item 1)
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — `exact_flag: true` with `executable: false` is the only change that clears a bit; the lock's `executable` or the recorded flag is what the apply left
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — sections are a heading and its own text, identified by their path of headings
  Wiki: must-read wiki/pages/testing/probes/update-probes.md — check every branch for the `.ctxm/base` copy: a released file loses it, so a wrong clean result is unrecoverable
  Wiki: read wiki/pages/core/formats/markdown/restore.md (new), wiki/pages/development/golden-vectors.md, wiki/pages/core/history/project-files.md
  Wiki: missing a probe rule for section-aligned merges: heading renames, level changes and deletions move a section's path (saved to agents/reviewer/merge-probe-heading-paths.md)
  Wiki: saved ~10 min (core/formats/markdown/update.md: its heading fallback pointed straight at the heading-edit probe)
  Wiki: cost ~10 min (diffy 0.4.2 HunkRange numbering and hunk grouping with context 0, read from the crate source)
- 2026-10-12: back to the worker, review round 2/3.
- 2026-10-12: round 2 submission b7c256f (any render section the user's side lacks sends the whole text to the
  overlap-only line merge; heading probe 273 clean, 63 conflicted, 0 wrong). Worker's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — the restore is a 3-way merge with base `rendered`, ours the disk, theirs the stored base; Markdown fell back to lines because the heading sets differ
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — the update falls back to the whole-text merge when a heading was added, removed, renamed or moved; the restore now does the same for any section the user's side lacks
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — `base_executable` is recorded at the first apply and kept by updates; `Release::Restore` with a recorded false clears the bit
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — sections are the heading and its own text; titles compare by level and collapsed whitespace
  Wiki: also used /home/adam/projects/context-manager/agents/reviewer/merge-probe-heading-paths.md (the reviewer's note on heading-edit probes; I used its edit kinds for my probe)
  Wiki: updated wiki/pages/core/formats/markdown/restore.md (the missing-section rule, the move known limit, the heading probe; trimmed to 576 words)
  Wiki: missing — a testing probe page for section-aligned merges. The reviewer's note covers it but sits in agents/reviewer/; the librarian may want it under wiki/pages/testing/probes/
  Wiki: saved ~10 min (agents/reviewer/merge-probe-heading-paths.md: it listed the heading edits to probe)
  Wiki: cost ~5 min (why a narrower drop rule failed: spacing carried by ours-only parts; now recorded in restore.md)
- 2026-10-12: dispatched to reviewer, review round 2.
- 2026-10-12: review round 2: PASS (probe 2906 clean, 1207 conflicted, no template text left in any clean result;
  non-blocking: restore.md could name the cost of the broader rule; the `OriginalFlag::Recorded` doc line still open).
  Reviewer's lines:
  Wiki: must-read wiki/pages/core/history/plans/unapply-plan.md — a clean restore releases the file and both stored copies, so a wrong clean result cannot be undone; a conflict holds the original
  Wiki: must-read wiki/pages/core/formats/markdown/update.md — the update falls back to the whole-text merge when a heading was added, removed, renamed or moved; the restore now does the same for a missing part
  Wiki: must-read wiki/pages/core/history/plans/original-flag.md — the flag rule is unchanged in round 2 (`restored_flag`, `exact_flag`)
  Wiki: must-read wiki/pages/core/formats/markdown/README.md — sections are lined up by their path of headings, which is why heading edits move them
  Wiki: must-read wiki/pages/testing/probes/update-probes.md — check every branch for the `.ctxm/base` copy: only a conflict keeps it
  Wiki: read wiki/pages/core/formats/markdown/restore.md (round 2 edit)
  Wiki: also used agents/reviewer/merge-probe-heading-paths.md (my round 1 note; extended with the round 2 result)
  Wiki: missing — a testing probe page for section-aligned merges (the worker flagged it too; the note in agents/reviewer/ is ready for the librarian)
  Wiki: saved ~10 min (agents/reviewer/merge-probe-heading-paths.md: the probe recipe and its edit kinds)
- 2026-10-12: Leader: the `OriginalFlag::Recorded` doc line goes to TSK-036 (it owns crates/core/src/unapply/** next).
