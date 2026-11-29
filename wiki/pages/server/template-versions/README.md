---
covers: [crates/server/src/api/versions.rs, crates/server/src/api/template.rs, crates/server/src/api/preview.rs, crates/server/src/api/lineage.rs, web/src/lib/api/version-types.ts, web/stub/versions.ts, web/stub/parameters.ts]
reviewed: 2026-11-29
---
# Template versions in the API

The server lists a template's versions the latest first and reads a template at one of them, read-only, through the core
functions `ctxm show` uses (behaviour `choose-template-version`, contract 0.7.0); the contract's words:
`docs/api/README.md`, Versions.

- **Rule (REQ-010 §2.7):** a template's page shows the latest version by default and lists every version; earlier
  versions are read-only.
- **Rule (REQ-010 A1.2):** versions are ordered by `x.y` as numbers, highest first, equal numbers by release time,
  newest first; every view uses this order.
- **Rule (REQ-010 A1.1):** a version is `x.y` or `x.y.z` with an optional suffix of letters, digits, `-` and `.`;
  anything else is refused.

## Reading order
1. `docs/api/openapi.yaml`: `listTemplateVersions`, the `OptionalVersion` parameter, the schemas `Version` (a pattern,
   never an enum), `Release`, `TemplateVersions`, and `version` on `Template` and `Flattened`.
2. `crates/server/src/api/versions.rs`: `TemplateAt` (the closed query `?name=[&version=]`) and `checked` (name, then
   version), `Released` (`find`, `open`), `ReadAt` (the `commit` and `version` an answer names), then
   `list_template_versions`.
3. `template.rs` (`getTemplate`: `requested_template`, `template_now`, `template_released`), then `preview.rs`
   (`previewTemplate`, the same split over `flatten` and `flatten_at`).
4. `refusal.rs`: `version` (`invalid-version`), `UnknownVersion` with no linker (`version-not-found`), `update`
   (`UpdateError` by variant, `plan-refused`).
5. `web/src/lib/api/version-types.ts` and `client.ts`; then `web/stub/versions.ts` and `parameters.ts`.
6. The tests (`extending.md`, Testing).

## How it is built
- **Order of checks** on a read at a version: the query (`bad-request` for a parameter the operation does not name, one
  given twice or a required one missing, in the stub's words: `../local-security/guard.md`), the name (`check_name`,
  `invalid-name`), the version (`Version::parse`, `invalid-version`), the release (`Releases::find`,
  `version-not-found`), then the read. The repository is opened first (`open_library` runs before `checked()`); nothing
  is read from the store before the grammar passed.
- **Where a version is read.** `getTemplate` opens the library at the release's own commit through the core's
  `open_release` (`Released::open`; the server holds no copy of its words), so the answer's `commit` is what was read;
  its lineage reads through the same releases, its plain links at that commit. `previewTemplate` calls `flatten_at`,
  which returns the release it read at, so `commit` and `version` come from that read (`Released::of_read`). One path
  lists releases: `checked_name`, then `Releases::of_template`. A release whose commit is gone is
  `500 library-unreadable` in the listing's words, which name the release, before the library is opened at that
  release's commit (`versions_refusals.rs`).
- **Read-only.** The editor's read (`getTemplateForEditing`) takes `TemplateName`, closed to `name`, so `version=` is
  refused rather than ignored; write bodies are closed already; a write's `readAt` from a read at a version is stale
  unless the library is still at that commit (`setTemplateDescription`, `saveTemplate`, `checkTemplate`:
  `library-changed`).
- **Names stay whole.** `name` is the template's raw name and the version travels in its own parameter, so `team@2.0` is
  always the template `team@2.0`.
- **Incoming.** `getIncoming` maps `plan_update`'s error through `refusal::update`: a recorded version whose release
  moved or is gone, an unknown or ambiguous commit, all `422 plan-refused`.

## The stub
`web/stub/versions.ts` (`StubVersions`) releases `rust` as the contract's `several` example lists it; every version
reads as the `atVersion` examples with that release's `commit` and `version`; every other template is never released. It
refuses in the server's order, reading the grammar from the contract's `Version` pattern (`ContractExamples.pattern`)
plus the core's length, number and `.lock` limits. `parameters.ts` refuses, on every operation, a parameter its contract
entry does not declare (`queryRefusal`, reading the contract through `ContractExamples.queryParameters`), a required one
left out and a value outside an `enum` (the `unreadableValue` example).

| Item | What it covers |
|---|---|
| `extending.md` | Adding a versioned read, the worked example, tests, what must not change |
