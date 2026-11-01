# Which name check each server operation uses (TSK-077 review, 2026-11-01)

- `check_relative` (core `library/paths.rs`): empty, hidden (Cc, Cf, Zl, Zp), `\`, absolute, `""`/`.`/`..`
  segments, trailing dot or space. `check_storable` = that plus no `.git` segment in any case.
- `getTemplate` / `read_manifest` (`api/template.rs`) and `getFragment` use `check_relative`: `a/.git` passes the
  check and is `404`. `composeTemplate` and, since TSK-077, `setTemplateDescription` use `check_storable`: `400`.
- The stub (`web/stub/library.ts`, `isStorableName`) copies `check_storable` in TypeScript; compare its hidden-character
  class with `ESCAPED_AS_CODE` in `web/stub/names.ts` (the core's set includes Zl, Zp).
- The stub's HOSTILE template names (RLO, ZWSP) are listed but are not storable, so saving their description in the
  stub is `400 invalid-name`, as the real server would answer.
