---
covers: [crates/server/src/api/**, docs/api/README.md]
reviewed: 2026-11-02
---
# The API's writes and the core pieces behind them

The server calls core pieces built for it (projects, compose, resolve, code marks) and a few writes, each joined to
the contract. The contract itself: `api-contract.md`.

## Core pieces built for the server (TSK-046)
Listed in `docs/api/README.md` too; the server (`local-server.md`) calls them.
- **Every registered project:** `Registry::every_project()` (`../core/history/registry.md`).
- **Compose:** since 0.2.0 (TSK-072, ADR-017) `library::compose`, then `LibraryWriter::store_copy`:
  `sources: [{ template, follow }]`, an optional `description`; a `join` is `bad-request`. Clashes:
  `409 variable-clash`, `entry-clash`.
- **Resolve with content:** `resolve::plan_resolve_with_content`; its `ResolvePlan` gives `id`, `change`,
  `executable`, `risks`, `before`/`content` for the diff, the write plan and `conflicts_left`
  (`../core/history/resolve.md`).
- **Code marks:** `apply::risks_of` is public; a resolution plan already carries them.

## Descriptions (TSK-072, REQ-003 §2.3)
- `setTemplateDescription` sends `getTemplate`'s `commit` back as `readAt` for `LibraryWriter::store_description`;
  a malformed name is `invalid-name` before its other refusals (TSK-077,
  `../core/library/writes/editing-descriptions.md`). A description that is no JSON string (`null`, `"\ud800"`) is
  `bad-request`. A new write joins the others in `docs/api/README.md` (Security, What it writes), `AppState`'s doc
  and `local-security/README.md`.

## Authored templates (TSK-084, REQ-004)
`createTemplate` and `saveTemplate` plan with `library::plan_new_template` or `plan_template_edit` and store with
`LibraryWriter::store_template`; `getTemplateForEditing` reads a template with its contents and marks;
`checkTemplate` (TSK-093) plans a draft as either save would and stores nothing, so it is no write. How they are
built: `template-editor/README.md`.

## CLI-only in 0.1
`apply`, `update`, `unapply` and `update --all`: the UI offers none (REQ-001 §4.8; review flow:
ADR-008, ADR-014 §3). `getIncoming` shows an update read-only with the plan identifier
`ctxm update --yes <id>` applies (`docs/api/README.md`).

