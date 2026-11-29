---
covers: [crates/cli/src/commands/unapply/taking_out.rs, crates/cli/src/commands/unapply/taking_out/**, tests/e2e/tests/cli_several_templates_update*.rs, tests/e2e/tests/cli_several_templates_unapply_held.rs, tests/e2e/tests/cli_pin_refusals_name_template.rs]
reviewed: 2026-11-29
---
# Taking one template out of several

`ctxm unapply --template <name>` on a project with other templates (TSK-156, REQ-009 §2.2, ADR-022 §2) plans with
the core's `plan_unapplying` (`../../core/history/plans/unapply-plan/several.md`) and writes an `UpdatePlan`.

## Flow (`unapply/taking_out.rs`)
1. The library is opened at `pin_after(history, name)`'s commit with `GitLibrary::open_at`, after the usual
   location, announcement and existence check (`commands::ensure_exists`): the templates left are re-planned at
   their pin, never at the library's current commit, so the plan does not move them. A pin `open_at` refuses
   (`UnknownCommit`, `AmbiguousCommit`, `NotACommitId`) is printed by `pin_refused` in the core's words for a
   recorded commit pin (`CommitPinRefusal`, `../../core/library/versions/port/commit-pins.md`), naming that first
   template left; `NotARepository` passes through as it is. A later template's pin is refused by the core, naming
   its own template.
2. `plan_unapplying` with `project_builtins()`; `Unapplying::Last` here means the lock lost the other templates
   since it was read: refused, nothing written. Core errors are exit 1 with their message.
3. `--yes`, review, dry-run hint, question, re-plan and write: `unapply/session.rs`'s `run`, `TakingOut`
   implementing its `Unapplying` trait (`README.md`), with "the project's files" as what can change (the library
   is pinned).
4. The registry: `registered.rs` as for 0.6 requests (`README.md`), with the plan's history. The template always
   leaves the lock (REQ-009 §6.2, TSK-169), so the project leaves the registry under it.
5. Exit 2 when the written plan leaves conflicted files (ADR-014), else 0; 3 when declined.

## Review (`taking_out/review.rs`)
- Heading `unapply template <name> (commit <c>, source <s>), keeping template <other>` (`templates <a>, <b>` with
  more), from the history before.
- Files are an update's (`update/review.rs`) wrapped in `TakenOutFile`: a `Drop` reads `remove` (no content after)
  or `restore`; other words are the update's. The core keeps no `KeptReason` here (TSK-155). A `Keep` the history after
the plan no longer names says `kept as it is; no longer managed` (the draft's words, `porcelain::KEPT_UNMANAGED`); one a
  template that stays still
  holds (1L, REQ-009 §6.2) gets `update`'s note, `no longer in the template: kept as it is (edited or deleted here)`
  (`UpdatedFile::note`, one source; owner: "Same as update").
  The `EXECUTABLE BIT REMOVED` mark is not shown: an `UpdatedFile` does not carry the flag before.
- The clash warning of the templates that stay, after the heading and before the files, as every review gives it
  (`../output-and-exit-codes/clash-warning.md`); the note when it could not be read.
- The conflict line and the code-running count as in an update's review.
- After the write: `Unapplied template <name>: the project no longer uses it; <n> managed files left.`, then the
conflicts with the resolve hint. No held files of the template taken out, so no finishing hint (`held_line` and
  `FINISH_HINT` are the 0.6
  summary's only).
- Porcelain: `porcelain::update_plan` with the taken-out template (its pin; the `clash` records after `plan`), then
  `unapplied` counting its files
  still managed. No `kept` records: the core has no reason to give.

## Tests
Unit: `taking_out/review/tests.rs`. E2e: `cli_several_templates_update.rs` builds a library with `game-code` and
`nix` both writing `CLAUDE.md` with `ApplySandbox`, applies both through the binary, and covers update of both,
`--template nix`, one file, the last template, plain `unapply` taking both out in one plan (dry run, then `--yes`
with the owner's edit kept; TSK-168, from `.ctxm/` alone: `../../core/history/plans/unapply-plan/several.md`), and an
unknown template. `cli_several_templates_update_leaves.rs` (TSK-169): `--template nix` where the owner edited the
README.md only nix wrote: `keep`, `no longer managed`, the edit stays, the lock lists only `game-code`.
`cli_several_templates_unapply_held.rs` (REQ-009 §6.2): a file `game-code` still holds, dropped by `nix` and edited,
gets `update`'s note, never "no longer managed".
