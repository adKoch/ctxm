---
covers: [crates/core/src/update/**, crates/core/src/history/save.rs, crates/cli/src/commands/update/**]
reviewed: 2026-10-12
---
# Probing an update

From the TSK-015 review. How the update plan treats files it stops managing:
`../../../core/history/plans/update/README.md`.

- **A file the template drops:** check every branch for its `.ctxm/base/<path>` copy. It is the user's file from
  before the first apply and the only copy ctxm has (REQ-001 P1: the original is recoverable).
- Unedited and existed before: the base is restored to disk, which keeps the original.
- Edited or deleted and existed before: the file stays in the history unchanged, copies included (`Record::Held`).
  Round 1 removed the base copy and left the file unmanaged, so the original was gone from ctxm.
- A dropped file that was `conflicted` leaves its markers on disk: check it is still reported (`Keep` carries the
  flag into the count).
- Later updates hold the file again; once the user reverts it (disk equals `rendered`) it becomes `Drop` and goes
  back to its base.
- Where to look: `release_changes` in `history/save.rs`, `update/released.rs`.

## Probing `ctxm update` by hand (TSK-035 review)
- A library in a few seconds, with a temporary `HOME` and `GIT_AUTHOR_*`/`GIT_COMMITTER_*` set:
  `CTXM_LIBRARY=<tmp>/lib ctxm library init`, write `lib/local/templates/<t>/template.toml` and
  `lib/local/fragments/<t>/...`, `git -C lib add -A && git -C lib commit`. Then `echo y | ctxm -C proj apply <t>`,
  change the library, commit again, `ctxm -C proj update --dry-run`.
- A user file the template later drops shows `drop ... restored to how it was before ctxm`; its `diff --incoming`
  goes from the merged file back to the user's original.
- "Changed while the question waited": `( sleep 0.7; echo x >> proj/a.md; echo y ) | ctxm -C proj update` must exit 1
  with nothing written; the e2e suite does not cover it.
- After a conflicting update a second `update` is "up to date" and exits 2; in `--porcelain` it prints the
  `up-to-date` record and a `conflict` record per file still conflicted (TSK-016).
- `update --all` by hand: apply the template to a few folders (`echo y | ctxm -C <p> apply <t>`), then delete one,
  remove another's `.ctxm/`, `git init` and commit a third and edit a file; `printf 'y\ny\n' | ctxm update --all <t>`.
  The registry is `$HOME/.local/share/ctxm/registry.toml`.
- git2 `statuses` with `disable_pathspec_match(true)` and a folder pathspec still takes in every file under that
  folder, also when its name holds `*`, `?` or `[`; a sibling `ab` is not matched by `a*` (TSK-043). Probe: `git
  archive HEAD | tar -x -C <scratch>`, add tests, then the copy's `scripts/test.sh --crate ctxm-cli <filter>`
  (`../../../development/git-work/recipes.md`, probe from a copy).
