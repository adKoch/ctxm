# Which name check each server operation uses (TSK-077 review, updated TSK-078 review, 2026-11-01)

- `check_relative` (core `library/paths.rs`): empty, hidden (Cc, Cf, Zl, Zp), `\`, absolute, `""`/`.`/`..`
  segments, trailing dot or space. `check_storable` = that plus no `.git` segment in any case.
- Since TSK-078: `getTemplate` (`read_manifest`) and `previewTemplate` (`api/library.rs`, after `open_library`, before
  `flatten`) use `template::check_name` = `check_storable` -> `invalid-name`. `setTemplateDescription` has its own
  identical private `check_name` in `api/description.rs` (proposal `server-template-name-check-twice.md`);
  `composeTemplate` checks in the core. `getFragment` keeps `check_relative`.
- The stub (`web/stub/library.ts`): `isStorableName` copies `check_storable`; `gitNameRefusal` refuses only the `.git`
  rule on the detail and preview routes (Leader decision), so the HOSTILE names (RLO, ZWSP) stay readable while their
  description save is `400 invalid-name`.
- Heading levels: `web/src/lib/markdown/headings.ts` (Svelte context, default 3); `TemplateScreen` sets 4.
  `markdown-preview.test.ts` asserts a file preview's `h3` after going through the template screen.
