# Which name check each server operation uses (TSK-077 review, updated TSK-078 and TSK-079 reviews, 2026-11-01)

- `check_relative` (core `library/paths.rs`): empty, hidden (Cc, Cf, Zl, Zp), `\`, absolute, `""`/`.`/`..`
  segments, trailing dot or space. `check_storable` = that plus no `.git` segment in any case.
- Since TSK-078: `getTemplate` (`read_manifest`) and `previewTemplate` (`api/library.rs`, after `open_library`, before
  `flatten`) use `template::check_name` = `check_storable` -> `invalid-name`. Since TSK-079 `setTemplateDescription`
  (`api/description.rs`) calls the same `template::check_name`, before `writing()`/`open_library`;
  `composeTemplate` checks in the core. `getFragment` keeps `check_relative`.
- The stub (`web/stub/template-names.ts` since TSK-079; `library.ts` uses it for the save, `contract.ts` for reads):
  `isStorableName` copies `check_storable`; `gitNameRefusal` refuses only the `.git`
  rule on the detail and preview routes (Leader decision), so the HOSTILE names (RLO, ZWSP) stay readable while their
  description save is `400 invalid-name`.
- Heading levels: `web/src/lib/markdown/headings.ts` (Svelte context, default 3); `TemplateScreen` sets 4.
  `markdown-preview.test.ts` asserts a file preview's `h3` after going through the template screen.
