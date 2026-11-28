---
covers: [crates/cli/src/commands/apply/drafted.rs, crates/cli/src/commands/apply/drafted/**, tests/e2e/tests/cli_apply_draft*.rs]
reviewed: 2026-11-28
---
# `ctxm apply` of the draft

`ctxm apply` with no template name applies the project's draft (TSK-170; REQ-009 §2.6, §2a.2). User-facing
description: `docs/cli.md` ("Applying the draft"). The core plan: `../../core/history/ctxm-folder/draft-apply.md`.

## Flow (`commands/apply/drafted.rs`)
1. `apply::run` branches on `ApplyArguments::template` (an `Option` since TSK-170); `--var` is accepted with no
   template.
2. `read_draft` before the library is opened; none is exit 1 ("name a template ... or make a draft"). The core
   joins the `--var` values (`Draft::with_given_values`, REQ-011 §2: given beats the draft's, later beats earlier)
   for the plan, review, identifier and lock; `draft.toml` is only read. A refused name: `` `--var <name>` is
   refused `` (`drafted/refusals.rs`).
3. `plan_draft` (pins: `pins.md`) at `library.commit()` with source `local` and `project_builtins`, the request `draft show` builds
   (one planning path, REQ-009 §3). Without `--var` the identifier is the one `draft show --porcelain` prints in
   its `draft` record and the files are byte for byte the preview's; with `--var` both differ.
4. `--yes` is checked by `Session::check_named_plan`, not `Confirmation::check_same_plan`, so the message
   (`refusals.rs`, `AnotherPlan`) can add that the library moved (`DraftPlan::library_changed`; all pinned: says the identifier holds the commit) and, with `--var`,
   name the values and keep them in its advice. Then `Confirmation` (with
   the same `--yes`, which then always agrees), `session::write` and `session::print_dry_run`, shared with every apply.
   `DraftPlan` implements `ReviewedPlan` through its `UpdatePlan`.
5. Exit code: `AppliedPlan::written_status` of the `UpdatePlan` (2 when conflicts remain).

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
  is `draft` (made at, planned at, identifier) and the setup's `draft-template`/`draft-own`/`draft-value`/`draft-pin`, as `draft
  show` (with `--var`, `draft-value` gives the joined values), then
  `porcelain::plan::update_files`. After the write, an `applied` record per template.
- **Values line:** `values: <name>=<value>, ...` at the margin (an indented line is a file's note);
  `draft::values_shown` quotes a value holding `, ` or `=`, empty, or with a space at either end.
- **Registry (`drafted/registered.rs`):** read once before the question (a broken registry refuses with nothing
  written); after the write the project is listed under each template of the new setup and unlisted under each
  template the draft took out. Each step is its own `Registration::prepare` (a fresh read), so one save never
  overwrites another; a `Registration` prepared early and recorded late would.

## Tests
E2e only (a `DraftPlan` comes only from the core): `cli_apply_draft.rs` (dry run, `--yes` against `draft show --out`,
porcelain, the `y` answer, status, a template added on top) and `cli_apply_draft_refusals.rs` (library moved, project
file changed, no draft, `--var` without one), each with its own library on `ApplySandbox`;
`cli_apply_draft_values.rs` (`--var` with a draft, one concept per test, on `ctxm_e2e::draft_sandbox`). The file
left behind:
`cli_draft_kept.rs` (it shows the review beside `draft show`; the scope glob `cli_apply_draft*` does not cover it).
