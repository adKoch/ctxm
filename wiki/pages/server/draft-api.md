---
covers: [crates/server/src/api/draft.rs, crates/server/src/api/draft/**, crates/server/src/api/status.rs, crates/server/src/api/incoming.rs, crates/server/src/api/presets.rs, crates/server/tests/contract/drafts.rs, crates/server/tests/contract/several_templates.rs, crates/server/tests/contract/draft_support.rs, crates/server/tests/contract/presets.rs, crates/server/tests/contract/withheld_rendered.rs]
reviewed: 2026-12-14
---
# Several templates, presets, instances and the draft's preview in the API

What the contract answers (0.6.0 for TSK-162; 0.7.0 adds `changedTemplates` and `clashes`; 0.8.0 adds format-2
presets, target previews and template instances for REQ-014) for projects with several templates, their own layer and
their draft, read-only: the web UI never writes a draft.

## Status (`getProjectStatus`)
- `templates` lists the history's applied instances in flattening order. Since 0.8.0 each `AppliedTemplate` carries
  `presets` (ordered preset names) and canonical `label` (`<name>` when plain, `<name>(p1,p2)` with presets).
- Each file carries `templates` (every instance label writing it, lock order, never `.`) and `own` (the project's own
  layer writes it too). `template` keeps 0.5.0's first-writer value for compatibility; the UI never displays it.

## Incoming update (`getIncoming`)
- Every template instance is planned as one whole (`update::plan_update`), each to its own pin. A project with none is
  `409 not-applied`; a recorded version whose release moved or is gone is `422 plan-refused`.
- `templates` and `template` carry canonical instance labels; since 0.8.0 `instances` (`TemplateInstance[]`) carries
  the structured `{ template, presets, label }` list. `clashes` is the plan's clash warning (`plan-warnings/README.md`).

## Draft preview (`getDraftPreview`, `GET /projects/draft?project=`)
- `api/draft.rs`: `read_draft`, then `preview_draft` at library `HEAD` with source `local` and
  `ProjectBuiltins::of_folder(<registered path>)`, matching `ctxm -C <project> draft show --porcelain` and `planId`.
- The answer carries `templates` (canonical instance labels), `instances` (`TemplateInstance[]`, since 0.8.0), `own`,
  `draftCommit`, `commit`, `libraryChanged`, `changedTemplates`, `planId`, `files` and `clashes`.
- Each file (`api/draft/previewed.rs`) carries its review, `managed`, `content`, `lineSources` (`template` with
  canonical instance or linked template label, `own`, `existing`) and `diff`. Denylisted rendered targets (including
  expanded directory-fragment children) are withheld (`withheld: true`, no content, sources or diff).
- Refusals: `404 not-registered`, `409 no-draft`, `409 draft-unreadable`, `422 plan-refused`.

## Presets and target preview (`getTemplate`, `previewTemplate`, 0.8.0)
- `getTemplate` adds `format` (`1` or `2`) and `presets` (`PresetSummary[]`, template-local overriding library).
- `previewTemplate` accepts optional `preset=` (comma-separated ordered preset names), answers `presets`, and renders
  format-2 targets (`FlatEntry.unrendered: true` when an unfilled variable keeps a target raw). Because
  `PresetScope::of_manifest` opens its own `ReadFrom` store internally, `previewTemplate` with `version=` + `preset=`
  reads library presets from the release commit by passing `ReadFrom::Release`. Malformed, empty, duplicate or repeated
  `preset=` is `400 bad-request` (value never echoed); unknown or unreadable preset is `422 library-error`.

## Reading guide
1. `docs/api/openapi.yaml` (`0.8.0`): `PresetSummary`, `Template`, `Flattened`, `FlatEntry`, `TemplateInstance`,
   `AppliedTemplate`, `Incoming`, `DraftPreview`, and `OptionalPreset`.
2. `crates/server/src/api/presets.rs`: shared `PresetSummaryAnswer`, `TemplateInstanceAnswer`, `parse_preset_query`,
   and preset/render refusal mapping.
3. `web/src/lib/api/types.ts`, `project-types.ts`, `draft-types.ts`, `client.ts`: `previewTemplate(name, version,
   presets)` and closed `0.8.0` TypeScript interfaces.
4. `web/stub/library.ts`, `versions.ts`, `draft-cases.ts`: format-2 `agent` template with presets (`claude`, `strict`)
   and multi-instance project `MULTI` (`/home/me/multi`).

## Extension note
- Every new response field must be listed in `required` in `docs/api/openapi.yaml` (contract tests treat objects as
  closed) and mirrored in `web/src/lib/api/**` and `web/stub/**`.
- Keep `preset=` query parsing through `parse_preset_query` and never echo rejected query values in error messages.
- Never parse `(` or `,` out of `label` in UI screens when structured `presets` or `instances` is present; display
  `shown` only and send `raw` back in requests.
- Keep `crate::denylist::is_denied` on rendered targets across `getLocalDiff`, `getIncoming`, `getDraftPreview`,
  covered by `withheld.rs` and `withheld_rendered.rs`.
