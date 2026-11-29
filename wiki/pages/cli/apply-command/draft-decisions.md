---
covers: [crates/cli/src/commands/apply/drafted/**, crates/cli/src/porcelain/draft.rs]
reviewed: 2026-11-28
---
# `ctxm apply` of the draft: decisions

The words, the porcelain and the registry of applying the draft (the flow: `draft.md`).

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
is `draft` (made at, planned at, identifier) and the setup's `draft-template`/`draft-own`/`draft-value`/`draft-pin`, as
  `draft
  show` (with `--var`, `draft-value` gives the joined values), then the `clash` records, then
  `porcelain::plan::update_files`. After the write, an `applied` record per template.
- **Values line:** `values: <name>=<value>, ...` at the margin (an indented line is a file's note);
  `draft::values_shown` quotes a value holding `, ` or `=`, empty, or with a space at either end.
- **Registry (`drafted/registered.rs`):** read once before the question (a broken registry refuses with nothing
  written); after the write the project is listed under each template of the new setup and unlisted under each
  template the draft took out. Each step is its own `Registration::prepare` (a fresh read), so one save never
  overwrites another; a `Registration` prepared early and recorded late would.

- **Clash warning:** the review prints the plan's clash groups after the setup and the library's move and before the
  file list, and porcelain the `clash` records after the setup records (`../output-and-exit-codes/clash-warning.md`);
  the note for clashes not read is written once after the review.
