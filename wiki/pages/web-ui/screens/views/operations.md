---
covers: [web/src/lib/api/**, docs/api/openapi.yaml]
reviewed: 2026-11-28
---
# The operations the UI calls

Release 0.1 scope (REQ-001 section 4; the rules: `../README.md`): browse, compose, preview (the flattened template),
status and diff, merge and resolve.

- TSK-019 built the library side: `getLibrary`, `listTemplates`, `getTemplate`, `getFragment`, `previewTemplate`,
  `composeTemplate`.
- TSK-072 (0.3, contract 0.2.0): `composeTemplate` takes `sources: [{ template, follow }]` and an optional
  `description`; `setTemplateDescription` saves a description read at `getTemplate`'s `commit` (`readAt`).
  The client's `Join` type is gone. Since TSK-073 Compose sends each source's own *Follow source template changes*
  toggle as its `follow`, and the description when one was written (`../../compose/README.md`).
- TSK-084 and TSK-093 (0.4, contract 0.3.0): the template editor's `getTemplateForEditing`, `createTemplate`,
  `saveTemplate` and `checkTemplate(save, request)` (a draft's marks or refusal, nothing stored); their types are
  in `author-types.ts`. `ApiError` and the refusal helpers live in `error.ts`, re-exported by `client.ts`.
- TSK-020 built the project side: `listProjects`, `getProjectStatus`, `getLocalDiff`, `getIncoming`, `getConflict`,
  `planResolution`, `resolveConflict`.
- TSK-163 (0.7, contract 0.6.0): `getDraftPreview` (`draft-types.ts`, not re-exported by `types.ts`); the status's
  and incoming's `templates` and the status's `own` are read, the status's `template` never shown (`draft.md`).
- REQ-010 d (0.8, contract 0.7.0): `getIncoming` and `getDraftPreview` carry `clashes` (`PlanClashes`, `clash-types.ts`,
  re-exported by `types.ts`); both screens show it through `lib/draft/ClashWarning.svelte` (`draft.md`).
- Apply, update, unapply and `update --all` are CLI-only in 0.1 (`../../../server/api-writes.md`). An update is shown
  read-only (`getIncoming`), with the command `ctxm update --yes <planId>` that applies exactly what was shown.
