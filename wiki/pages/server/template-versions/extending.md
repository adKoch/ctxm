---
covers: [crates/server/src/api/versions.rs, crates/server/tests/contract/versions.rs, crates/server/tests/contract/versions_refusals.rs, crates/server/tests/contract/versions_writes.rs, crates/server/tests/contract/versions_support.rs, crates/server/tests/contract/incoming_pins.rs, crates/server/tests/contract/schema.rs, web/stub/versions.ts]
reviewed: 2026-11-28
---
# Adding a versioned read

How to let another read take `version=` as `getTemplate` and `previewTemplate` do, how to test it, and what must stay as
it is (`README.md`).

## Steps
1. **Contract.** Add `$ref: '#/components/parameters/OptionalVersion'` to the operation, `400`, `404` (and `500`)
   responses if missing, and `version` (`oneOf` `Version` or `null`) to its answer, in `required` too; the operation's
   description names the core function at a version. A field added moves the minor version (`../api-contract.md`).
2. **Query.** Take `Params<TemplateAt>` and call `checked()` first: it checks the name, then the version (the extractor
   refuses a parameter the operation does not name, before `checked()` runs). A read that must never be read at a
   version keeps `Params<TemplateName>`, which refuses `version`.
3. **Decide, then read.** One function matches `requested.version`: `None` reads the library as it is now, `Some` finds
   the release (`Released::find`, `version-not-found`) and reads there: in the store `Released::open` gives, or through
   the core function the CLI uses for `<template>@<version>`. Two functions, `<read>_now` and `<read>_released`, each
   one level of detail.
4. **Answer.** Build `commit` and `version` from `ReadAt::now(library)` or `ReadAt::of(&released)`; nothing else says
   where a read was.
5. **Client and stub.** The client method takes `version?: Version` and adds it with `withVersion`; the type gets
   `version: Version | null`; `StubVersions` gets a method passing the operation's `now` and `at` reads to `#read`, and
   the contract stub routes to it.

## Worked example: `previewTemplate`
`getTemplate` was the first read at a version; the preview followed the steps: `OptionalVersion` and `version` on
`Flattened` with the `atVersion` example (1); `preview.rs` takes `TemplateAt` (2); `requested_preview` picks
`preview_now` (`flatten`) or `preview_released` (`flatten_at`, so the API and `ctxm show coding@2.0` cannot disagree)
(3); `preview(name, &flattened, read_at)` names the template alone, as `flatten_at` names the whole `coding@2.0` (4);
`previewTemplate(name, version?)` and `StubVersions.preview` (5). `getFragment` takes no version (its query is closed to
`path`); an earlier version's page shows fragments as text.

## Testing
- `versions_support.rs`: `versioned()` is `coding` released at 2.0 and 3.0 (3.0 links `extra@1.0`) and changed since,
  `extra` at 1.0, with the server started; `STATES` are the three descriptions, `released` the two commits. `read` and
  `refused` send a GET and check the reply against the contract; `leaks_into` says whether a text names a release's
  commit or the library's path.
- `versions.rs`: the order against `ctxm show`'s `version` records (`CODING_AS_ACCEPTED`), unreleased and unknown
  templates, each read against its release, the preview against `flatten_at`.
- `versions_refusals.rs`: every read in `READS_AT_VERSION` gets each `malformed()` and unknown version; a parameter a
  read does not name; the guard. A new versioned read joins `READS_AT_VERSION`.
- `versions_writes.rs`: `following` and `naming` list the writes a page could send after reading an earlier version,
  each refused with the library's folder byte for byte unchanged.
- `incoming_pins.rs`: `getIncoming` on a moved and a gone release (the e2e `lock_pins` sandboxes), home and library
  unchanged.
- `schema.rs` checks a `Version` field with `Version::parse` itself (`VERSION_PATTERN` must equal the contract's
  pattern, or the check fails loudly); `self_check.rs` proves it refuses one.

## What must not change
- The name and the version travel apart; nothing splits `name` at `@`.
- The grammar is the core's: the contract's pattern describes it, the server never relaxes it, the stub reads the
  pattern from the contract.
- A read at a version never answers the library as it is now, and no operation that writes, or reads for writing, takes
  a version.
- A version or release refusal is a word of the contract (`invalid-version`, `version-not-found`), never
  `library-error`, and names no commit or path it was not given.
