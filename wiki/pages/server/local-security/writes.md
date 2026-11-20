---
covers: [crates/server/**, docs/api/README.md]
reviewed: 2026-11-19
---
# What the local server may write and send

The writes the local server allows, the registered-projects rule and the denylist (ADR-008; `README.md` has the rest).

- `composeTemplate`: one library commit, no project file.
- `setTemplateDescription` (REQ-003 §2.3, TSK-072): one library commit changing only a local template's
  `description`, read at the commit the page names (`readAt`); a library changed since is `409 library-changed`,
  uncommitted user changes of that `template.toml` are `409 unsaved-changes` and stay.
- `createTemplate`, `saveTemplate` (REQ-004, TSK-084): one library commit holding one template's `template.toml`
  and its own fragment files under `local/fragments/<name>/`, read at `readAt`; refused alike when stale or over
  uncommitted user work. Written content for a denylisted path or target is `403 denied-path`
  (`../template-editor/README.md`). `checkTemplate` (TSK-093) plans the same body and writes nothing; it is guarded and
  refuses denylisted content as they do.
- `resolveConflict`: one managed file the lock marks conflicted, and the lock, all or nothing, and only the plan
  `planResolution` returned (its review: change, `EXECUTABLE`, code marks, diff), named by `planId`. A file changed
  since is `409 plan-changed`.
- Nothing else: apply, update and unapply stay with the CLI and its question (`../api-writes.md`).
- Projects are only the registered ones; any other path is `not-registered`, never read.
- File content goes out only for a path the lock lists, and, read-only, for a file the project's draft would write
  (`getDraftPreview`, `../draft-api.md`; `docs/api/README.md`, "Only managed files"). It follows the denylist below.
- Content of a denylisted path (last segment `.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, SSH private key
  names) is never sent or accepted, but the file is still listed: status as usual, diffs and fragments with
  `withheld: true` and no content; `getConflict` and a resolution with content are `403 denied-path` (table:
  `docs/api/README.md`, Denylist). Secret detection is for uploads to a hosted server (later): local
  content never leaves the machine.
- A route that sends file content or diff lines (`getLocalDiff`, `getIncoming`, `getDraftPreview`) withholds a denied
  path with `crate::denylist::is_denied`, and has one test in `crates/server/tests/contract/withheld.rs` on the
  `secrets_applied` fixture (`.env` listed, `withheld: true`, no content or lines). Add a route, add its test.
