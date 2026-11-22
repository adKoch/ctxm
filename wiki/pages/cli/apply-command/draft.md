---
covers: [crates/cli/src/commands/apply/drafted.rs, crates/cli/src/commands/apply/drafted/**, tests/e2e/tests/cli_apply_draft*.rs]
reviewed: 2026-11-22
---
# `ctxm apply` of the draft

`ctxm apply` with no template name applies the project's draft (TSK-170; REQ-009 §2.6, §2a.2). User-facing
description: `docs/cli.md` ("Applying the draft"). The core plan: `../../core/history/ctxm-folder/draft-apply.md`.

## Flow (`commands/apply/drafted.rs`)
1. `apply::run` branches on `ApplyArguments::template` (an `Option` since TSK-170); `--var` is accepted with no template: `with_values` joins its values to a copy of the draft (a later one wins, over the draft's too), which the plan, the review, the identifier and the lock use. Nothing is stored: `draft.toml` is only read, so a dry run, a No or a refusal leaves it byte for byte.
2. `read_draft` before the library is opened; none is exit 1 ("name a template ... or make a draft").
3. `plan_draft` at `library.commit()` with source `local` and `project_builtins`, the request `draft show` builds,
   so the identifier is the one `draft show --porcelain` prints in its `draft` record (one planning path, REQ-009 §3).
4. `--yes` is checked by `check_named_plan`, not `Confirmation::check_same_plan`, so the message can add that the
   library moved (`DraftPlan::library_changed`: the draft's commit is not the planned one). Then `Confirmation` (with
   the same `--yes`, which then always agrees), `session::write` and `session::print_dry_run`, shared with every apply.
   `DraftPlan` implements `ReviewedPlan` through its `UpdatePlan`.
5. Exit code: `AppliedPlan::written_status` of the `UpdatePlan` (2 when conflicts are left).

## Decisions
- **Words:** the review and the written line name the setup with `added::setup_named` (`template a` / `templates a,
  b`, then `, then the project's own` when a file of the history after belongs to `.`); adding a template to a
  project with an own layer says the same (`added::joined_setup`). "The project's own" is `status::OWN`, and
  `status::writer_named` turns a lock name into words; `draft` uses the same `OWN`. The source is `apply::SOURCE`,
  also `draft show`'s.
- **Left behind (TSK-172):** each file is reviewed as a `DraftedFile` (`drafted/reviewed.rs`): an update's file
  whose note becomes `kept as it is; no longer managed` (`porcelain::KEPT_UNMANAGED`) when it is kept and the history
  after the plan does not name it, as `draft show` says from `PreviewFile::managed`. Porcelain adds a
  `no-longer-managed` record per such file after every file's records (`plan::update_files` is per plan, not per
  file).
- **Porcelain:** no `plan` record (its template field has no value for a draft; ADR-014 keeps its fields). The review
  is `draft` (made at, planned at, identifier) and the setup's `draft-template`/`draft-own`, as `draft show`, then
  `porcelain::plan::update_files`. After the write, an `applied` record per template.
- **Registry (`drafted/registered.rs`):** read once before the question (a broken registry refuses with nothing
  written); after the write the project is listed under each template of the new setup and unlisted under each
  template the draft took out. Each step is its own `Registration::prepare` (a fresh read), so one save never
  overwrites another; a `Registration` prepared early and recorded late would.

## Tests
E2e only (a `DraftPlan` comes only from the core): `cli_apply_draft.rs` (dry run, `--yes` against `draft show --out`,
porcelain, the `y` answer, status, a template added on top) and `cli_apply_draft_refusals.rs` (library moved, project
file changed, no draft, `--var` without one); `cli_apply_draft_values.rs` (`--var` with a draft: review, identifier, lock, `draft.toml` untouched, quoting), each with its own small library on `ApplySandbox`. The file left behind:
`cli_draft_kept.rs` (it shows the review beside `draft show`; the scope glob `cli_apply_draft*` does not cover it).
