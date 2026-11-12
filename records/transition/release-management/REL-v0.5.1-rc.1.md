---
release: v0.5.1-rc.1
plan: records/transition/release-management/v0.5.1-plan.md
requirement: REQ-005
commit: tag v0.5.1-rc.1 on 43f17ee (final testing on 28db50e; after it only the tester's new tests, wiki upkeep and TSK-127's version change, reviewed)
status: accepted
approved_by: adam koc (chat, 2026-11-12 — "Approve")
---

# Release candidate v0.5.1-rc.1: JSON fixes from your first install, `ctxm version`

This release fixes what your v0.5.0 install smoke test found (2026-11-10), and adds `ctxm version`.

- **Array entry changed on both sides is now a conflict.**
  - Before: if you and the template changed the same JSON array entry differently, for example one Stop hook as
    `echo mine` and `echo theirs`, `ctxm update` kept both entries, so both hooks would run.
  - Now: `ctxm update` marks the file CONFLICT, and you settle it with `ctxm resolve` as with any other conflict
    (ADR-020 amendment 1, TSK-125).
  - The same change on both sides stays clean, even if one side also added another entry next to it (TSK-129).
- **`ctxm version`** prints what `ctxm --version` prints and is listed in `ctxm help` (TSK-126).
- **Unapply after a resolved conflict:** no behaviour change. The smoke-test finding was the rule working: the file
  was kept, and unapply said why. Tests now fix this behaviour in place (TSK-124).

## Scope
- **Tasks:** TSK-124, 125, 126 (your choices); TSK-127 (version); TSK-128, 129, 130 (corrections and fixes found in
  review, on standing approval or a Leader decision within ADR-020).
- **Milestone:** one milestone, with final testing on 28db50e. It passed, and one report was settled as working as
  designed (see the decisions).
- **Review:** every task merged after review PASS, in round 1, apart from TSK-124 in round 2.

## Results
- `scripts/check.sh`: all six steps `ok`, about a minute.
- Final testing:
  - every scenario passed;
  - new CLI tests for the hook conflict, the same change on both sides, and a change on one side
    (`tests/e2e/tests/cli_json_array_replace.rs`).
  - Not re-run: the browser and install runs. No web or install code changed.
- Stress test (random JSON update cases), now aware of the new array rule: 900,000 cases across seeds, no wrong or
  hidden-conflict result. Run against the 0.5.0 code, it finds the old bug 146 times in 50,000 cases.
- Binary: 7,943,256 bytes (0.5.0: 7,935,064). Archive `ctxm-0.5.1-source.tar.gz`. The API contract stays at 0.4.0.

## Acceptance checklist
| # | Check | How | Expected |
|---|---|---|---|
| 1 | Everything builds and passes | `scripts/check.sh` | six steps `ok` |
| 2 | Install the new version | `scripts/install.sh`, then `ctxm --version` and `ctxm version` from another folder | both print `ctxm 0.5.1` |
| 3 | Version in help | `ctxm help` and `ctxm help version` | `version` is listed with a one-line description, and its usage shows |
| 4 | Hook changed on both sides | Template and project both have the same Stop hook. Change its command in the project (`echo mine`) and in the template (`echo theirs`), then `ctxm update` | `CONFLICT` on `.claude/settings.json`, exit 2; `ctxm status` says `conflicted`; after you edit out the markers, `ctxm resolve` ends it |
| 5 | Same change on both sides | Make the same change to the hook in both | `ctxm update` is clean and the hook is there once |
| 6 | Change on one side | Change the hook only in the template | `ctxm update` is clean and takes the template's hook |
| 7 | Unapply after a resolved conflict | Resolve a conflict on a key the template added by keeping your value, then `ctxm unapply` | the file is kept with the line "kept as it is: your edits conflict with removing the template's part"; `ctxm unapply --take-original <file>` gives the original back |

## Important decisions and trade-offs
- **Array entries have no identity** (no key such as a hook's `matcher`); they are compared as whole JSON values,
  by position.
  - An entry both sides replaced is the same replacement when one side's new entries contain the other's: that
    merges clean as the union.
  - Otherwise it is a conflict. For example `[X, Y]` against `[X, Z]` is a conflict, and `[A]` against `[B, A]` is
    clean.
  - So a conflict can be raised where a person would see none, but ctxm never silently gets a merge wrong.
- **Entries your project had before the first apply stay yours.** Final testing reported this case:
  1. The project already had exactly the template's hook before `ctxm apply`.
  2. The template later changed that hook.
  3. `ctxm update` kept the old hook next to the new one.

  This is the design (ADR-020 §2: nothing of the project's is removed): the update builds on the file as it was
  before ctxm, where that hook was the project's own. If you want ctxm to take over entries a project already had,
  that is a new requirement.
- **Unapply after a resolved conflict (TSK-124):** `ctxm resolve` stores only that the conflict is done, so ctxm
  cannot tell your resolution from an ordinary edit. Settled as working as designed (the Leader, within ADR-020 §6):
  - a key the template added and you edited keeps the whole file, with the reason printed;
  - `--take-original` finishes the job.
- **One possible extra conflict on unapply:** a `.json` file added with the `replace` merge type, where you edited
  an entry that the original had in another form at that place, is now kept on unapply (the original stays in
  `.ctxm/`) instead of merging clean. This case is rare.

## Not covered / known limits
- No identity matching for array entries (for example hooks by `matcher`).
- The stress test checks only clean results, so it cannot spot an unneeded conflict.
- Unchanged from 0.5.0: TOML spacing loss (left for later), Chrome only, no `.jsonc` or YAML, one template per
  project, and no CLI way to change a file already in a template: `template add` adds entries only, so use the web
  editor or the library's git repository.

## Owner decision
Approve → tag `v0.5.1`. Changes → fix tasks → `v0.5.1-rc.2`.

## Acceptance log
- 2026-11-12: the owner approved v0.5.1-rc.1 ("Approve"). Tagged `v0.5.1` on 43f17ee (the rc.1 commit) and pushed.
