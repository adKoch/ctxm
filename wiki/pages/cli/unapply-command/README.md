---
covers: [crates/cli/src/commands/unapply.rs, crates/cli/src/commands/unapply/request.rs, crates/cli/src/commands/unapply/session.rs, crates/cli/src/commands/unapply/registered.rs, crates/cli/src/commands/apply/session.rs, tests/e2e/tests/cli_unapply*.rs, tests/e2e/src/unapply_sandbox.rs, tests/e2e/src/draft_sandbox.rs]
reviewed: 2026-12-13
---
# `ctxm unapply`

Built in TSK-036 (ADR-004, ADR-014, ADR-016; REQ-001 §6); one template of several since TSK-156, every template of
several at once since TSK-168 (REQ-009 §2.2). User-facing description: `docs/cli.md`. What the plan holds:
`../../core/history/plans/unapply-plan/README.md`. The steps after planning are the apply's
(`../apply-command/README.md`).

| Item | What it covers |
|---|---|
| `review.md` | The review, the kept files' notes and the summary after the write (0.6 requests) |
| `taking-out.md` | `--template <name>` with other templates left: the library at their pin, review, exit 2 |
| `session.md` | The session shared by the three commands: `ReviewedPlan`, `Confirmation`, `session::run` |

## Flow (`commands/unapply.rs`)
1. `Request::of` (`unapply/request.rs`): `--template <name> [-p <preset>]...` (or quoted `<name>(p1,p2)`, parsed via
   `parse_instance_label`; clap refuses it with a file or `--take-original`), nothing `Everything`, `<file>` one file,
   `--take-original <file>` the original as it was; `--take-original` without a file is refused first.
2. The history is read as `update` reads it (`update::planner::applied_project`): no lock is "not managed by ctxm",
   no template is refused. `Request::templates_in` picks the instances: every one for `Everything`, the targeted
   instance via `History::resolve_instance` (a bare name with only preset instances applied refuses listing them and
   `-p`/`--preset`; an unlisted instance is `NotApplied` plus "nothing was written", before any library is opened),
   or a file's first instance label.
3. `--template` with another template left (`Request::leaves_others`) goes to `taking_out.rs` (`taking-out.md`).
   Else `plan_unapply` from `.ctxm/` alone (`Unapply::core_request`): `Everything` on several templates is the
   core's `Everything` (TSK-168), on one 0.6's `Template(name)` (same identifier); `--template` on the only one too.
   The project's built-ins (`apply::project_builtins`) go with it for an own layer's parts (TSK-169), which the
   core renders with the template defaults the lock keeps (REQ-011 §3,
   `../../core/history/ctxm-folder/own-layer-defaults.md`): still no library. A lock from 0.7 keeps none; the
   refusal names the part (`.ctxm/own/<file>`) and the variables, and says to run `ctxm update` first, which needs the
   templates in the library: bring back one that is gone, or point ctxm at the library that holds it. `taking_out.rs`
   refuses `--template` when the others' plan finds a variable only the leaving template filled
   (`DefaultLeaves`): set a value on a draft first (`ctxm draft set-var`, then `ctxm apply`).
4. `--yes` checked, review (`review.md`, or `porcelain::unapply_plan` naming the first template), dry-run hint,
   question, re-plan after `y`, write, registry: `unapply/session.rs` (below).
5. The registry (`registered.rs`, `Unregistration`): the bare template names `before` lists and `after` no longer has
   any instance of (so unapplying one preset instance keeps the project registered while a sibling instance of the same
   template remains; duplicates are collapsed when removing several instances at once). Loaded before the question so
   an unreadable registry refuses with nothing written; removed after the write, summary printed first.
6. Exit 0 after a write, kept files or not; 3 unless the answer is `y`.

## The shared session
The confirmation steps of apply, update and unapply: `session.md`.

## Tests
Unit: `unapply/review/tests.rs` (on `UnappliedFile` values), `unapply/taking_out/review/tests.rs` (on
`UpdatedFile` values), `porcelain/plan/tests.rs`, `porcelain/tests.rs`. E2e: `cli_unapply.rs` (full unapply, one
file, the last file, `--take-original`, porcelain), `cli_unapply_review.rs` (dry run, marks, kept file finished with
`--take-original`, `--yes`, `d`, end of input), `cli_unapply_refusals.rs` (each refusal, a registry that cannot be
saved), `cli_unapply_folders.rs` (the user's folders stay, the cleared bit in the review; own builders),
`cli_unapply_own_defaults.rs` (an own part reading a template default: kept, a stale identifier, a 0.7 lock; on
`ctxm_e2e::draft_sandbox`). The first four share
`ctxm_e2e::unapply_sandbox::applied_team`: the user's `CLAUDE.md` and executable `run.sh`, then template `team` (a
Markdown section, `run.sh` replaced, `notes.md` created) applied through the binary; the conflicted case uses
`update_sandbox`. Two templates: `cli_several_templates_update.rs` (`taking-out.md`).
