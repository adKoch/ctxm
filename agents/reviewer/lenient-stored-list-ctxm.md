# Lenient reads of a stored list in .ctxm/ (TSK-157 review, 2026-11-18)

- A plan that removes the files a stored `.ctxm/` file lists (draft contents: `draft/store.rs` `stored_targets`)
  reads that list leniently so a broken file can still be dropped. Check what happens when the file is not TOML at
  all (git conflict markers in a committed `.ctxm/` file): the list reads empty and the listed files stay, silently.
- A case-only rename of a stored path (`CLAUDE.md` -> `claude.md`): case-folded "kept" checks keep the old file
  from being removed; on a case-sensitive file system the old file stays behind. Removing both in one plan is
  refused as `DuplicatePath`, so this needs a decision, not a one-line fix.
- The port cannot list a folder, so any file not named in a stored list cannot be cleaned up by core.
