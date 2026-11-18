---
covers: [crates/cli/src/commands/unapply/taking_out.rs, crates/cli/src/commands/unapply/taking_out/**, tests/e2e/tests/cli_several_templates_update*.rs]
reviewed: 2026-11-18
---
# Taking one template out of several

`ctxm unapply --template <name>` on a project with other templates (TSK-156, REQ-009 §2.2, ADR-022 §2) plans with
the core's `plan_unapplying` (`../../core/history/plans/unapply-plan/several.md`) and writes an `UpdatePlan`.

## Flow (`unapply/taking_out.rs`)
1. The library is opened at `pin_after(history, name)`'s commit with `GitLibrary::open_at`, after the usual
   location, announcement and existence check (`commands::ensure_exists`): the templates left are re-planned at
   their pin, never at the library's current commit, so the plan does not move them.
2. `plan_unapplying` with `project_builtins()`; `Unapplying::Last` here means the lock lost the other templates
   since it was read: refused, nothing written. Core errors are exit 1 with their message.
3. `--yes`, review, dry-run hint, question, re-plan and write: `unapply/session.rs`'s `run`, `TakingOut`
   implementing its `Unapplying` trait (`README.md`), with "the project's files" as what can change (the library
   is pinned).
4. The registry: `registered.rs` as for 0.6 requests (`README.md`), with the plan's history. A held file keeps the
   template listed, so it stays registered.
5. Exit 2 when the written plan leaves conflicted files (ADR-014), else 0; 3 when declined.

## Review (`taking_out/review.rs`)
- Heading `unapply template <name> (commit <c>, source <s>), keeping template <other>` (`templates <a>, <b>` with
  more), from the history before.
- Files are an update's (`update/review.rs`) wrapped in `TakenOutFile`: a `Drop` reads `remove` (no content after)
  or `restore`; other words are the update's. The core keeps no `KeptReason` here (TSK-155), so a `Keep` only says
  `kept as it is;` and either `its original stays in .ctxm/` (the plan's history still manages it) or `no longer
  managed`. The `EXECUTABLE BIT REMOVED` mark is not shown: an `UpdatedFile` does not carry the flag before.
- The conflict line and the code-running count as in an update's review.
- After the write: `Unapplied template <name>: the project no longer uses it; <n> managed files left.` (or "files
  of it kept with their original keep it listed"), the held files with the 0.6 finishing hint, then the conflicts
  with the resolve hint.
- Porcelain: `porcelain::update_plan` with the taken-out template (its pin), then `unapplied` counting its files
  still managed. No `kept` records: the core has no reason to give.

## Tests
Unit: `taking_out/review/tests.rs`. E2e: `cli_several_templates_update.rs` builds a library with `game-code` and
`nix` both writing `CLAUDE.md` with `ApplySandbox`, applies both through the binary, and covers update of both,
`--template nix`, one file, the last template, plain `unapply` taking both out in one plan (dry run, then `--yes`
with the owner's edit kept; TSK-168, from `.ctxm/` alone: `../../core/history/plans/unapply-plan/several.md`), and an
unknown template.
