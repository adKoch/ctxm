---
id: TSK-013
title: Project history — the .ctxm/ lock and stored copies, and the project files port (core side)
status: completed
requirement: REQ-001
release: 0.1
milestone: 3
branch: task/TSK-013-project-history
depends_on: [TSK-010, TSK-011]
scope: [crates/core/src/lib.rs (registration line), crates/core/src/history/**, Cargo.toml (dependency lines), Cargo.lock, wiki/pages/core/history/**, wiki/pages/architecture/ports-and-adapters.md, wiki/pages/core/rendering/** (`.j2` decision on a new sibling page; README.md is at the word limit)]
wiki:
  - wiki/pages/security/README.md   # the path rule (ADR-008) as the whole security view
  - wiki/pages/core/rendering/README.md   # the ADR-007 `.j2` decision to record (page is near the word limit: put long text elsewhere)
  - wiki/pages/core/history/update-and-unapply.md   # how the history is used later (TSK-015); ADR-014 review step
  - wiki/pages/architecture/workspace.md   # a new adapter crate and dependency rules (ADR-012)
  - wiki/pages/core/library/templates.md   # canonical paths, merge types, executable flag in the model
  - wiki/pages/testing/library-path-probes.md   # path shapes to probe: absolute, `..`, symlink escapes
  - wiki/pages/testing/probing-refusals.md   # probing one refused construct per case
  - wiki/pages/development/rust-workspace.md   # adding a crate
  - wiki/pages/development/working-in-worktrees.md   # Cargo.lock merges with parallel tasks
rounds: { review: 3/3, defect: 0/3 }
found_by:
approved_by: adam koc (release plan 0.1; ADR-004, ADR-008, ADR-014)
---
## Must read
[worker, reviewer, tester]
- wiki/pages/core/library/writing-copies.md   # closest model for an adapter that writes with rollback (TSK-022): order, checks, cleanup
- wiki/pages/core/history/ctxm-folder.md   # the history model and the lock this task builds (ADR-004, ADR-014)
- wiki/pages/core/history/project-files.md   # the ProjectFiles port: all-or-nothing writes, paths inside the project
- wiki/pages/architecture/ports-and-adapters.md   # port in the core, adapter in its own crate; record the port's signatures here

## Goal
Each project records what ctxm put into it — the applied templates with their pins and project values, and per managed
file its `base` and `rendered` copies (ADR-004) — and ctxm writes a project's files through one port that never
leaves the project folder and changes either all of a plan's files or none (ADR-004, ADR-008).

## Acceptance criteria
```gherkin
Scenario: the lock records what was applied
  Given a template applied at commit C with project value lang = "go"
  When the history is saved and read back
  Then `.ctxm/ctxm.lock` holds the template, its source and commit C, the project values, and every managed file with
    its merge type and executable flag, and reading it back gives the same history

Scenario: base and rendered copies are kept per managed file
  Given CLAUDE.md existed before the first apply and .claude/settings.json did not
  When the apply's history is saved
  Then `.ctxm/` holds CLAUDE.md's base (its bytes before the apply) and both files' rendered output, and records that
    settings.json had no base

Scenario: project values follow the variable-name rule
  Given project values whose names are not identifiers or are reserved (`project`, `true`, ...)
  When the lock is saved or read
  Then they are refused with the same named error as template variables
```

## Constraints
- The core holds the history model, the lock format and the `ProjectFiles` port (pure, ADR-002), with an in-memory
  implementation for tests. The port lets an adapter write a plan of files all or nothing and refuse paths that leave
  the project; the file-system adapter itself is TSK-028.
- Executable flag per file comes from TSK-025's library model (if TSK-025 is not merged yet, carry the flag in the
  model and wire it when it lands — say which).
- Lock format: TOML, human-readable, stable ordering; canonical paths (TSK-010); a format version number.
- Decide the ADR-007 `.j2` opt-in suffix (adopt or drop) and record it in the rendering page.
- ctxm never edits `.gitignore` (ADR-014).
- Dependencies per ADR-012.

## Out of scope
- The file-system adapter (TSK-028); the commands (TSK-014..016); 3-way update logic (TSK-015 wires it).

## Testing notes
Use temporary project folders; inject failures (a read-only file, a folder where a file goes) to prove rollback.

## Release notes
(internal) Projects remember what ctxm applied, safely.

## Log
- 2026-10-11: created by the Leader (release plan 0.1, milestone 3; ADR-014 settled the CLI). Wave 1, parallel with
  TSK-025, TSK-026, TSK-027.
- 2026-10-11: Leader: split after the librarian flagged the size — the file-system adapter (all-or-nothing writes, path safety on disk) moved to TSK-028; this task keeps the core side.
- 2026-10-11: librarian batch 1dc7dbd set `wiki:` and Must read. Dispatched to worker (worktree), wave 1 in parallel.
- 2026-10-11: submission f01d828 on task/TSK-013-project-history. Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — checks first, then temp writes and index, and remove everything placed on failure; I used that order for the adapter rollback description.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock holds templates with source and commit, values, and per file path, merge type and executable flag, with a stored base absent when the apply created the file.
  Wiki: must-read wiki/pages/core/history/project-files.md — all-or-nothing writes, with unsafe paths refused before any write (absolute, `..`, symlink escapes).
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port trait lives in the core and the adapter is its own crate; the page needed the port's signatures recorded.
  Wiki: read records ADR-004, ADR-007, ADR-008, ADR-014; wiki/pages/security/README.md, core/history/update-and-unapply.md, core/rendering/README.md, core/library/template-toml.md
  Wiki: updated core/history/{README,ctxm-folder,project-files}.md, architecture/ports-and-adapters.md, core/rendering/README.md
  Wiki: created core/rendering/j2-suffix.md
  Wiki: saved ~10 min (project-files.md and ctxm-folder.md already spelled out the lock fields and the port behaviour) | cost ~5 min (finding that `problem_with` and `escaped` were not visible outside `library/`)
  Dependency: none
- 2026-10-11: Leader: the out-of-scope edit (two `pub(crate) use` re-exports in library/mod.rs, one visibility change in variables.rs, no behaviour change) is accepted — it is what "reuse, don't copy" needs. `.j2` suffix dropped (recorded as an ADR-007 clarification). Stale "TSK-013" mentions in template-toml.md go to the librarian. Merges cleanly with main after TSK-025. Dispatched to reviewer, review round 1.
- 2026-10-11: review round 1: CHANGES REQUESTED (3 blocking: lock parse errors printed raw (ESC reaches the terminal); the port refuses only symlinks leaving the project — in-project links like `.ctxm -> .` redirect history writes; `read_copy` cannot tell a lost stored copy from "no base", so unapply could delete a user's original. ~30 hostile locks otherwise refused correctly; round trip byte-exact). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — "nothing is written through a symlink" and the order checks, files, index, with cleanup on failure. I used it as the bar for finding 2.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base = false` means the apply created the file and unapply removes it. That is why a lost base copy (finding 3) must not look the same as an absent one.
  Wiki: must-read wiki/pages/core/history/project-files.md — the adapter must refuse symlink escapes and `NotAFile` before its first write. Its wording ("leading outside the project") is the gap in finding 2.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port lives in the core and the adapter in its own crate. I checked that the recorded signatures match port.rs.
  Wiki: read records ADR-004, ADR-007 (with Clarifications), ADR-008, ADR-014; .claude/rules/clean-code.md, verification.md; development/working-in-worktrees.md; testing/probing-refusals.md, testing/library-path-probes.md; core/history/update-and-unapply.md; core/rendering/j2-suffix.md
  Wiki: saved ~10 min (working-in-worktrees.md probe-crate recipe; library-path-probes.md listed the ESC-in-toml-error case) | cost ~5 min (whether the port's symlink rule covers in-project links: nowhere said)
- 2026-10-11: Leader decisions: (2) the port contract: the adapter refuses any path that passes through a symlink, in the project or in `.ctxm/` (as writing-copies.md); (4) read the version first; (5) add `RollbackFailed`; (6) refuse paths that collide case-insensitively and file/folder overlaps at read time and in `WritePlan`; (7) add a "keep the stored base" option for updates; `Remove` cleans up emptied folders inside `.ctxm/` only — project folders are left; (8)–(9) do; (10) no change (Windows is not a target). Findings sent to the worker, review round 1/3.
- 2026-10-11: resubmission b73af5b after `git merge main` (3 blocking fixed; 4–9 done). Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — "nothing is written through a symlink" is the model for the stricter any-symlink port contract.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock holds templates, values and per-file merge type and executable flag, and base is absent when the apply created the file; updated for MissingCopy, version order and collisions.
  Wiki: must-read wiki/pages/core/history/project-files.md — all-or-nothing writes and refused unsafe paths; updated with ThroughSymlink, RollbackFailed, Remove cleanup and BaseCopy::Keep.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port lives in the core and the adapter in its own crate; updated with the symlink and rollback contract.
  Wiki: also used wiki/pages/security/README.md (the path rule), wiki/pages/testing/library-path-probes.md and wiki/pages/testing/probing-refusals.md (one construct per case)
  Wiki: updated core/history/{ctxm-folder,project-files}.md, architecture/ports-and-adapters.md, core/rendering/{README,j2-suffix}.md
  Wiki: missing core/library/template-toml.md still says "apply (TSK-013)" and "Project values (TSK-013) too" (lines 54 and 60); it is outside scope.
  Wiki: saved ~8 min (project-files.md, ctxm-folder.md and writing-copies.md already carried the contract wording) | cost ~3 min (found the `FlatEntry` assumption was wrong after merging main)
  Dependency: none
- 2026-10-11: Leader: one more `pub(crate) use` re-export (`escaped_keeping_lines`) accepted. Dispatched to reviewer, review round 2.
- 2026-10-11: review round 2: CHANGES REQUESTED (1 blocking: the new file-is-folder check is quadratic — a 100k-file hostile lock takes 30 s on every command. Non-blocking: whether a managed file that is itself a symlink is refused; case folding is Unicode lowercase only; test placement and a long wiki line). All round-1 fixes hold; the port contract is enough for TSK-028 and TSK-014..016 without core changes. Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — "nothing is written through a symlink", and target paths are refused when a "file, folder or symlink, even dangling" is there. That is the basis for finding 2.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base = false` means the apply created the file. I checked `read_base` returns `None` only then, and `MissingCopy` otherwise.
  Wiki: must-read wiki/pages/core/history/project-files.md — the adapter refuses any path through a symlink, plus `NotAFile`, `RollbackFailed` and `Remove` cleanup inside `.ctxm/` only. I checked the trait doc says the same.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port lives in the core and the adapter in its own crate. The recorded contract now matches port.rs.
  Wiki: read records ADR-004, ADR-007 (Clarifications), ADR-008, ADR-014; testing/library-path-probes.md, testing/probing-refusals.md, development/working-in-worktrees.md
  Wiki: saved ~10 min (working-in-worktrees.md probe crate: the round 1 probe was reused unchanged) | cost ~5 min (timing the lock at several sizes to confirm the quadratic growth)
- 2026-10-11: Leader decisions: (2) a path whose last component is a symlink (e.g. `CLAUDE.md -> AGENTS.md`) is refused with `ThroughSymlink` for both reading and writing — ctxm never reads through or replaces a user's link; state it in the trait doc and project-files.md; (3) document that lock-time folding is Unicode lowercase only and the adapter refuses changes that resolve to one file; (4) do. Findings sent to the worker, review round 2/3 (next review is the last).
- 2026-10-11: resubmission 42da2bb (blocking fixed: O(n log n) collision check with 100k-entry tests; symlinked last component refused for read and write; folding documented; nits done). Worker's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — nothing is written through a symlink, and a failure removes what was placed; the symlinked-file rule follows it.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — the lock fields and the base copy absent when the apply created the file; updated with the Unicode-lowercase folding note.
  Wiki: must-read wiki/pages/core/history/project-files.md — all-or-nothing writes and refused unsafe paths; updated so the last component of a path counts as a symlink.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port is in the core and the adapter is its own crate; the TSK-028 line is re-wrapped and mentions symlinked files.
  Wiki: also used wiki/pages/testing/library-path-probes.md and wiki/pages/testing/probing-refusals.md (one construct per case)
  Wiki: updated core/history/{ctxm-folder,project-files}.md, architecture/ports-and-adapters.md
  Wiki: missing core/library/template-toml.md still has the old "(TSK-013)" references (lines 54 and 60), which are outside scope.
  Wiki: saved ~5 min (the pages already held the contract text to extend) | cost ~3 min (the first `range::<str,_>` form did not compile for a `BTreeSet<&str>`)
  Dependency: none
- 2026-10-11: dispatched to reviewer, review round 3 (last).
- 2026-10-11: review round 3: PASS (collision check 0.19 s / 1.0 s / 2.1 s at 20k / 100k / 200k entries; last-component symlink rule specified and tested; the port contract is enough for TSK-028 and TSK-014..016 without core changes. Nits: two long lines; wall-clock asserts in two tests). Reviewer's lines:
  Wiki: must-read wiki/pages/core/library/writing-copies.md — "nothing is written through a symlink", including when the target itself is a symlink. The new last-component rule now matches it.
  Wiki: must-read wiki/pages/core/history/ctxm-folder.md — `base = false` means the apply created the file. The page now also records Unicode-lowercase folding and the O(n log n) check, which match collision.rs.
  Wiki: must-read wiki/pages/core/history/project-files.md — the adapter refuses any path through a symlink, now including a symlinked file. I checked that it agrees with the trait doc.
  Wiki: must-read wiki/pages/architecture/ports-and-adapters.md — the port is in the core and the adapter is its own crate. The TSK-028 line now names symlinked files and `RollbackFailed`.
  Wiki: read testing/library-path-probes.md, testing/probing-refusals.md, development/working-in-worktrees.md; records ADR-004, ADR-007, ADR-008, ADR-014
  Wiki: saved ~10 min (the probe crate from round 1 was reused, and only the timing and plan cases were added) | cost ~0 min
- 2026-10-11: merged into main; scripts/check.sh on main: all ok.
