# The local server's API (contract 0.8.0, release 0.9)

`openapi.yaml` beside this page is the contract between the local server (`ctxm serve`, TSK-018) and the web UI
(TSK-019, TSK-020): every operation with its request, response and error schemas and examples. This page holds what
the schemas cannot: which need each operation serves, the core function and the CLI command it matches, how text is
escaped, how the server keeps other web pages out, and what stays CLI-only. `scripts/check-api.sh` validates the
document as OpenAPI 3.x (it runs in `scripts/check.sh`).

Sources: REQ-001 §4.8 and §6, REQ-003 §2.3, REQ-004, REQ-009 §2.4, §2a.4, §2a.7, REQ-010 §2.7 and A1.2, REQ-014, ADR-002, ADR-008, ADR-014, ADR-017,
ADR-022. The CLI's behaviour
(`../cli.md`) is the reference: an operation answers what the matching command prints, in the same words.

## Operations
All paths are under `/api/v1`. Names and paths go in query parameters (a template name or file path may hold `/`),
raw and percent-encoded. An operation takes only the parameters its row shows, none where it shows none; any other,
one given twice, a required one missing, or a value it cannot read, is `400 bad-request` before anything is read or
written (network-security rules 1 and 3, contract 0.7.0). The message is one line and never shows a value:
`unknown query parameter "x"` (the name escaped, quoted and cut after 40 printed characters), `a query parameter is
given twice` (none named), `missing query parameter "name"` or `a query parameter has a value the operation cannot
read` (a value outside the parameter's `enum`, such as `checkTemplate`'s `save=copy`). The `BadRequest` examples
`undeclaredParameter` and `unreadableValue` hold the first and the last, and the UI's stub says each in the same words.

| Need (REQ-001 §4.8, §6) | Operation | Method and path | Core (`ctxm_core`) | CLI |
|---|---|---|---|---|
| browse | `getLibrary` | `GET /library` | the CLI's library resolution, `GitLibrary::commit` | the `library` record |
| browse | `listTemplates` | `GET /templates` | `LibraryStore::list_templates`, `Manifest::parse`, `library::lineage` | `templates` |
| browse | `getTemplate` | `GET /templates/detail?name=[&version=]` | `LibraryStore::read_template`, `Manifest::parse`, `library::lineage`, `PresetScope::list_available`; at a version in the library `library::open_release` opens at its release (`Releases::find`) | (the `template.toml`) |
| browse (REQ-010 §2.7) | `listTemplateVersions` | `GET /templates/versions?name=` | `Releases::of_template`, `Releases::latest_first` | `show` (records `version`) |
| browse | `getFragment` | `GET /fragments?path=` | `LibraryStore::{fragment_exists, read_fragment, is_executable, list_fragment_files}` | none |
| preview | `previewTemplate` | `GET /templates/preview?name=[&version=][&preset=]` | `library::flatten` (`Flattened`), `PresetScope::resolve`, `Flattened::preview_targets`; at a version `library::flatten_at` | `show`, `show <template>[@<version>] [-p <preset>]` |
| compose | `composeTemplate` | `POST /templates/compose` | `library::compose` (a `follow` flag per source), then `LibraryWriter::store_copy` | none |
| describe (REQ-003 §2.3) | `setTemplateDescription` | `POST /templates/description` | `LibraryWriter::store_description` | none |
| author (REQ-004) | `getTemplateForEditing` | `GET /templates/edit?name=` | `LibraryStore::{read_template, read_fragment, is_executable, list_fragment_files}`, `plan_template_edit` (marks) | none |
| author (REQ-004) | `createTemplate` | `POST /templates/new` | `library::plan_new_template`, then `LibraryWriter::store_template` | `template new`, `template add` |
| author (REQ-004) | `saveTemplate` | `POST /templates/edit` | `library::plan_template_edit`, then `LibraryWriter::store_template` | `template add` |
| author (REQ-004 §4) | `checkTemplate` | `POST /templates/check?save=new\|edit` | `library::plan_new_template` or `plan_template_edit`, not stored | none |
| status | `listProjects` | `GET /projects` | `registry::parse_registry`, `Registry::every_project` | (the registry) |
| status | `getProjectStatus` | `GET /projects/status?project=` | `status::project_status` | `status` |
| diff | `getLocalDiff` | `GET /projects/diff?project=[&file=]` | `status::compare`, `status::local_diff` | `diff` |
| diff | `getIncoming` | `GET /projects/incoming?project=[&file=]` | `update::plan_update` (no values) | `update --dry-run`, `diff --incoming` |
| preview (REQ-009 §2.4) | `getDraftPreview` | `GET /projects/draft?project=` | `draft::read_draft`, `draft::preview_draft` | `draft show`, `draft show <file>` |
| merge | `getConflict` | `GET /projects/conflict?project=&file=` | `history::read_rendered` and the file on disk, `resolve::find_marker`, `apply::risks_of` | (the file and `.ctxm/`) |
| resolve | `planResolution` | `POST /projects/resolution/plan` | `resolve::plan_resolve_with_content`, or `plan_resolve` without content (below) | `resolve` (its checks) |
| resolve | `resolveConflict` | `POST /projects/resolution` | the same plan, then `ProjectFiles::write_all` | `resolve` |

- **Library.** Found as the CLI finds it (`CTXM_LIBRARY`, then `ctxm config library`, then the default) when the
  server starts; every request reads it at its current `HEAD` commit, which responses name.
- **Projects** are only the registered ones (`../cli.md`, the registry). `project` is the absolute path as the
  registry lists it; any other path is `not-registered`, so the server never reads or writes a folder the user did
  not apply a template to. A registered folder that is gone is listed `missing`, never an error (ADR-004).
- **Template names** are checked alike on every template operation (read, preview, versions, compose, describe,
  create, save, check): a malformed
  one (`../x`, `a/.git`, `.GIT/x`) is `400 invalid-name`, never `404`, as the library can never hold it.
- **Lineage** (REQ-006, contract 0.5.0): each `listTemplates` entry and the `getTemplate` answer carry `lineage`,
  what the template inherits from: its `direct` links, the templates reached through them (`indirect`, with the
  template whose link reaches it first as `via`; one reached both ways is listed once, as `direct`), and its
  `forked-from` sources (`forked`, with their commit). `inLibrary` says whether the library holds the template now
  (a deleted copy source, a missing link). A link cycle, a missing or unreadable linked template is the lineage's
  `problem` (the preview's words), never a refusal; a listed template whose `template.toml` cannot be read has
  `lineage: null` beside its `problem`. At a version (below), `inLibrary` and the links are the release's.
- **Versions** (REQ-010 §2.7, A1.2, contract 0.7.0): `listTemplateVersions` lists a template's releases (`version`,
  its `commit`, `releasedAt` in Unix seconds) the latest first, in the order `ctxm show` prints them: `x.y[.z]` as
  numbers, highest first, equal numbers by release time, newest first. Empty for a template never released;
  `404 template-not-found` when the library holds neither the template nor a release of it. `getTemplate` and
  `previewTemplate` take `version=` and then answer the template as that release holds it, everything it links
  included, with the release's `commit` and the `version` read (`null` without one). The version is a pattern in
  the contract, never a list, and the core's grammar decides: `..`, `2.0/x`, `2.0@1` or `2.01` is
  `400 invalid-version`, a version the template has no release of `404 version-not-found`. A read at a version is
  read-only: `getTemplateForEditing` and the writes take no version (a `version` parameter or field is
  `400 bad-request`, as any the operation does not name), and a write sent with a release's `commit` as `readAt` is
  `409 library-changed` unless the library is still at that commit, where the release and the template now are one
  content: only the template as the library holds it now is ever written.
- **Format 2, presets and template instances** (REQ-014, contract 0.8.0): `getTemplate` returns `format` (`1` or
  `2`) and `presets` (`PresetSummary[]`, sorted by name, template-local overriding library). `previewTemplate` takes
  optional `preset=` (comma-separated ordered preset names; malformed, empty or duplicate is `400 bad-request` with
  the value never echoed; unknown or unreadable preset is `422 library-error`), answers `presets`, and renders
  format-2 targets (`FlatEntry.unrendered` is `true` when an unfilled variable keeps a target expression raw).
  `getProjectStatus` carries `presets` and canonical `label` (`<name>` or `<name>(p1,p2)`) on each `AppliedTemplate`;
  `getIncoming` and `getDraftPreview` carry structured `instances` (`TemplateInstance[]`), and their `templates` (and
  `lineSources` in `getDraftPreview`) carry canonical instance labels.
- **Compose** takes `sources: [{ template, follow }]` in order and an optional `description` (ADR-017): a followed
  source becomes a `link` entry and follows that template's changes, a copied one's entries are copied and recorded
  in `forked-from`. A copied and a followed source that set one variable, or use one fragment for one target, are
  `409 variable-clash` or `409 entry-clash`. The 0.1 body's `join` is `400 bad-request`.
- **Describe** replaces a local template's description as one library commit. `readAt` is the `commit` of the
  `getTemplate` answer the page read: a library that moved on since is `409 library-changed`, a `template.toml`
  with changes that are not committed `409 unsaved-changes`, a malformed name (`../x`, `a/.git`)
  `400 invalid-name`, a name that is no local template `404 template-not-found`.
- **Author** (REQ-004, ADR-019): `getTemplateForEditing` gives a local template with each entry's fragment content
  (a directory fragment: its files), target, merge type, `render` and code marks (the marks the core's plan of the
  unchanged template gives, `plan_template_edit`), the variables, the description and the `commit` read.
  `createTemplate` and `saveTemplate` take the whole template after the save: entries `link`, `written` (content
  stored at `local/fragments/<name>/<path>`) or `kept` (a fragment the template uses, left as it is), and `readAt`.
  Refused in this order, nothing written: a malformed body `400 bad-request`, a malformed name `400 invalid-name`,
  written content for a denylisted path or target `403 denied-path`, a library that moved on since `readAt`
  `409 library-changed` (before planning, so a plan never refuses for a change the page did not see), then the
  core's refusals (`template-exists`, `template-not-found`, `not-kept`, `fragment-exists`, `conflicting-fragment`,
  `overlapping-fragments`, `shared-fragment`; an unsafe target or path, an unknown merge type or a missing link
  `422 library-error`) and the store's (`unsaved-changes`). The answer says what was stored: `change`
  (`created`, `changed`, or `unchanged` when nothing was written), the entries with their marks, the fragment files
  `written` and `removed`.
  `checkTemplate` takes the same body and plans it as the save named by `save` (`new`: `createTemplate`, `edit`:
  `saveTemplate`) would, without storing it, so the page shows each entry's code marks before the save (ADR-019
  §4): the same refusals in the same order, except the store's `unsaved-changes`, which only the save finds; the
  answer is the save's with the commit checked, and nothing is written. Any other `save` is `400 bad-request`.
- **Incoming** makes the plan `ctxm -C <project> update --dry-run` makes (no `--var`, the same project built-ins),
  so `planId` is the identifier the CLI prints and `ctxm update --yes <planId>` applies exactly what the UI showed.
  Every template of the project is planned as one whole, as `ctxm update` plans them (REQ-009 §2a.4): since contract
  0.6.0 a project with several templates is planned, never refused; `templates` lists them in order, `template`,
  `fromCommit` and `toCommit` are the first one's, as the `plan` record names it. Since contract 0.7.0 (REQ-010 §2.6)
  each template moves to its own pin, its latest version or, never released, the library's commit, so `toCommit` is
  the first template's pin after the update, which can be an older release commit than `fromCommit`; a recorded
  version whose release moved or is gone is `422 plan-refused`.
- **Several templates and the own layer** (contract 0.6.0): each `getProjectStatus` file names every template that
  writes it (`templates`, lock order) and whether the project's own layer does (`own`). The own layer is never a
  template name in an answer; the UI words it, as the CLI says "the project's own". `template` keeps its 0.5.0
  meaning, the porcelain `file` record's first writer (`.` for a file only the own layer writes).
- **Draft preview** (`getDraftPreview`, contract 0.6.0): the project's draft previewed by `preview_draft` at the
  library's current commit with source `local`, the plan `ctxm apply` of the draft runs, so `planId` is the one
  `ctxm draft show --porcelain` prints and `ctxm apply --yes <planId>` applies. It lists the draft's `templates`
  and own targets (`own`), `draftCommit`, `commit`, `libraryChanged` (the library moved for a template the draft holds no pin for) with those templates (`changedTemplates`, contract 0.7.0), and every file: its review (as
  `getIncoming`'s), `managed` (false for a file the applied draft no longer manages), `content`, one `lineSources`
  entry per line (`template` with its name, `own`, or `existing`: already in the file) and `diff` against the file
  on disk. Reading only: the UI never writes a draft. No draft is `409 no-draft`; a stored draft that does not read
  `409 draft-unreadable`; a draft without templates, or one that cannot be planned, `422 plan-refused`.
- **Clash warning** (`clashes` on `getIncoming` and `getDraftPreview`, contract 0.7.0; REQ-010 d): the warning the
  plan carries (`UpdatePlan::clashes`, `DraftPreview::clashes`), as the `clash` record of `ctxm status` names it.
  `{ state: read, groups }` lists one group per template and pair of pins whose layers write the same entries: the
  `template`, the `replaced` pin and the `used` one (the layer linked later, whose entries are written), each a
  word (`version`, `commit`, `now`: the core's `LayerPin::name`) with its version or commit, `removedBy` (a newer
  release that would remove the clash and what it links, each `<template>@<version>`, or null) and the `entries`
  (fragment and target). No group means nothing clashes. `{ state: unread }` means the library could not be read
  for the clashes: it is never "nothing clashes", it carries no reason (the store's words can name paths of the
  machine; `ctxm status` in the project gives it), and the plan, its `planId` and the status are the same either
  way: the warning informs and never decides the write. `getIncoming` plans every template at its latest release,
  so a remedy shows where a draft holds a template at an older version. Names and paths are labels; an entry is
  its two paths and never content, so a clash on a denylisted target names the path alone.
- **Resolve** with `content` writes that content to the conflicted file and clears its flag in one all-or-nothing
  `write_all`: the refusals are `plan_resolve`'s, checked against the content as if it were on disk (no marker may
  be left). Without `content` it is `ctxm resolve`: the file on disk is checked and only the lock changes. Either way
  `ctxm status` then shows the file `modified`, `unchanged` or `missing`, not `conflicted` (REQ-001 §6). The plan
  identifier is hex SHA-256 over a version tag, the lock, the file on disk and the content: the same inputs give
  the same id.
- **What a resolution writes**, stated by its review in the apply's words (`change`, `executable`, `marks`):

  | File on disk | `content` | `change` | Written |
  |---|---|---|---|
  | exists | differs from it | `modify` | the content, with the file's own executable flag |
  | exists | absent, or the same bytes | `unchanged` | only the lock |
  | missing (a modify/delete conflict) | given | `create` | the content, with the executable flag the lock records for the file (`ManagedFile::executable`, the flag ctxm writes it with) |
  | missing | absent | `unchanged` | only the lock: the file stays deleted |

  `executable` is the flag the file has after the write; `marks` are the code-running reasons of that file (path,
  flag, content), for `create` and `modify` alike, and `codeRunningChanges` is 1 when a written file has any.
  Deleting a file that exists is not a resolution the API offers: the user deletes it, then resolves without content.

## Core pieces built for the server
The four pieces the operations needed beyond the CLI's were added in TSK-046; the server (TSK-018) calls them.
- **Every registered project:** `Registry::every_project()` gives each project path once with its templates
  (`RegisteredProject { path, templates }`), in path order, templates in name order.
- **Compose by link:** `library::compose_link(store, &LinkRequest { name, sources })`, the counterpart of
  `compose_copy`. It makes a `template.toml` with one `link` entry per source, in order, refuses what `compose_copy`
  refuses (a taken or non-canonical name, no source, a source twice, a missing or broken source, a cycle; the same
  `CopyError`s) by flattening the new template before anything is stored, and returns a `CopyPlan` without
  fragments, which `LibraryWriter::store_copy` stores as one library commit. Since contract 0.2.0 (TSK-072)
  `composeTemplate` calls `library::compose`, which mixes followed and copied sources.
- **Resolve with content:** `resolve::plan_resolve_with_content(files, path, content)` runs `plan_resolve`'s
  checks on the content in place of the file (the file on disk is still read: a symlink is refused) and plans file
  and lock as one `write_all`. Its `ResolvePlan` (also `plan_resolve`'s) gives `id()` (the plan identifier above),
  `change()` (`Create`, `Modify`, `Unchanged`), `executable()`, `risks()`, `code_running_changes()`, `before()` and
  `content()` (the diff's two sides; `None` before is `/dev/null`) and `conflicts_left()`.
- **Code marks of a resolved file:** `ResolvePlan::risks()`; `apply::risks_of(path, content, executable)` is public
  for any other file.

## Text: raw or escaped (ADR-014 §4)
Every string that comes from a template, a library, a project or the registry is one of three kinds; the schema of
each field says which.
- **Labels** (`Label`: names, paths, sources, descriptions, variable names and values) carry both forms: `raw`, the
  exact string, used only to send back in a request, and `shown`, the core's `escaped` form (the CLI's escaping),
  the only one the UI displays as text.
- **Content** (`Content`: file and fragment bytes) is raw, `utf-8` text or `base64` for bytes that are not UTF-8,
  for the editor. The UI shows control and invisible characters visibly (as the CLI's diff writes them `\u{X}`) and
  never renders content as HTML.
- **Diff lines** (`DiffLine`) are exactly what `ctxm diff` prints: content escaped line by line with
  `escaped_keeping_lines`, paths with `escaped`. Error `message`s are the core's messages, already escaped.

Fixed words (file states, change kinds, merge types, marks, warnings, kept reasons, exit meanings) are plain strings
from closed lists, the same words as the CLI's porcelain records (`../cli.md`); they are never escaped. Kept reasons
(`conflict`, `deleted`, `created-and-edited`) belong to `unapply`, which the 0.1 API does not offer (below); an
unapply review added later reuses them as its `kept` words.

## Exit-code meanings
Four responses carry `cli`, the exit code the matching command would give and its meaning: `ProjectStatus`,
`LocalDiff`, `Resolved` and `Error`. The meanings are `success` (0), `error` (1), `conflicts-left` (2) or `aborted`
(3) (ADR-014 §5). The others mirror no command's exit code (`getIncoming` mirrors `ctxm diff --incoming`, which
exits 0; its `conflictedFiles` says what `ctxm update` would leave). `getProjectStatus` and `resolveConflict` give 2
while a file is conflicted, as `status` and `resolve` do; `getLocalDiff` gives 1 when a managed file cannot be read,
as `diff` does; every error response gives 1. `aborted` is never sent: the UI asks no question the server waits on.

## Security (ADR-008)
The server runs on the user's machine and can write the library and project files, so a page on another site must
not be able to drive it.
- **Localhost only.** The server binds `127.0.0.1` and nothing else; if it cannot listen there it does not start,
  and 0.1 has no option to bind another address.
- **A token per start.** Each start makes a new random 256-bit token and prints the UI's address with it in the URL
  fragment (`http://127.0.0.1:<port>/#token=<hex>`), which browsers never send to a server. The UI keeps it in
  `sessionStorage` and sends `Authorization: Bearer <token>` with every API request. A request without it, or with
  another, is `401 unauthorized` (compared in constant time). No cookie is used, so a browser never adds credentials
  on its own. `ctxm serve` only prints the address, to its own output; it never opens a browser with it, as passing
  the address to `xdg-open` or `open` would show the token in the process list to other local users, who can reach
  `127.0.0.1` too.
- **Host and Origin.** Every request, the UI's files included, must have `Host` `127.0.0.1:<port>` or
  `localhost:<port>`; any other is `403 forbidden` (a DNS-rebinding page has its own host name). A request with an
  `Origin` header other than `http://127.0.0.1:<port>` or `http://localhost:<port>` is `403 forbidden`.
- **No cross-origin access.** The server sends no `Access-Control-Allow-*` header and answers `OPTIONS` with 403, so
  another origin can neither send the token header nor read a response. A request with a body must be
  `application/json` (`415` otherwise), which no plain HTML form can send. Bodies over 16 MiB are `413`.
- **Headers.** API responses: `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`. The UI's page:
  `Content-Security-Policy: default-src 'self'; style-src 'self' 'nonce-<n>'; frame-ancestors 'none'`, so it cannot
  be framed or load scripts or styles from elsewhere. `<n>` is a new random nonce per response of the page, also
  written into it as `<meta name="ctxm-csp-nonce" content="<n>">` so the UI can give it to CodeMirror
  (`EditorView.cspNonce`). Scripts get no nonce and no `'unsafe-inline'`: the UI has no inline script, and uses no
  feature that injects a `<style>` element without the nonce (Svelte transitions and animations).
- **What it writes.** Five operations write, nothing else, one at a time: `composeTemplate` (a new template in
  the library: one commit, no project file), `setTemplateDescription` (the `description` of one local template's
  `template.toml`: one commit, no project file), `createTemplate` and `saveTemplate` (one template's
  `template.toml` and its own fragment files under `local/fragments/<name>/`: one commit, no project file) and
  `resolveConflict` (one managed file the lock marks conflicted, and the lock). `checkTemplate` takes a body as
  the writes do but writes nothing.
  Nothing is written to a project without the review the CLI shows: `resolveConflict` writes only the plan
  `planResolution` returned and the UI showed (the diff, the change, the `EXECUTABLE` flag and every code-running
  mark, the same as the `d` diff and marks of `ctxm apply`), named by its `planId`; a file edited since is
  `409 plan-changed`, nothing written. Apply, update and unapply stay with the CLI and its question (below).
- **Only managed files.** File content goes to or comes from the server only for a path the project's lock lists
  (and fragments of the library), or, read-only, for a file the project's draft would write (`getDraftPreview`:
  the result planned from the library and the project's own files). Nothing leaves the machine: secret detection belongs with uploads to a hosted
  server (later, ADR-008).
- **Denylist.** A path whose last segment is `.env`, `.env.*`, `*.key`, `*.pem`, `*.p12`, `*.pfx`, `id_rsa`,
  `id_dsa`, `id_ecdsa` or `id_ed25519` (case ignored) is denylisted. Its content is never sent or accepted; the file
  itself is still listed, so a project that manages `.env` keeps its status and diff views:

  | Operation | A denylisted path |
  |---|---|
  | `getProjectStatus` | listed as any file (no content is sent) |
  | `getLocalDiff` | listed with its state, `withheld: true` and no `lines`; also when asked for with `file=` |
  | `getIncoming` | its `ReviewedFile` has `withheld: true`; `lines` hold no line of its diff |
  | `getDraftPreview` | its file has `withheld: true`, `content: null`, no `lineSources` and no `diff` |
  | `clashes` of both plan replies | named as an entry's `target` (a path only; a clash carries no content) |
  | `getFragment` | `withheld: true`, `content: null` (a directory's file list is names only and stays) |
  | `getConflict` | `403 denied-path` |
  | `planResolution`, `resolveConflict` | with `content`: `403 denied-path`; without: allowed (only the lock changes), `lines` empty |
  | `getTemplateForEditing` | a file entry whose fragment path or target is denylisted: `withheld: true`, `content: null` |
  | `createTemplate`, `saveTemplate`, `checkTemplate` | a `written` entry with a denylisted `path` or `target`: `403 denied-path`; a `kept` one carries no content and is allowed |

  The UI says the content is withheld and that `ctxm diff` (or the user's editor) shows it.

## What the 0.1 web UI does not do
`apply`, `update`, `unapply` and `update --all` stay CLI-only in 0.1; the UI offers none of them as a write.
- REQ-001 §4.8 gives the web UI browse, compose, preview, status and diff, merge and resolve; none of the four.
- Each writes many files that can run code after the review and question of ADR-008 and ADR-014 §3 (`--dry-run`,
  `--yes <id>`, the re-plan after `y`); the CLI is where that flow is built and tested. A server that cannot apply,
  update or unapply cannot be made to, whatever page reaches it.
- `update` is shown, read-only: `getIncoming` returns its review and diff with the plan identifier, and the UI names
  the command (`ctxm update --yes <planId>`) that applies exactly that plan.
- Drafts (REQ-009) are made, applied and dropped with the CLI; `getDraftPreview` only shows the draft's result, read
  the same way.
- `unapply` decides per file what to keep and holds originals in `.ctxm/` (kept reasons `conflict`, `deleted`,
  `created-and-edited`); `update --all` walks the registry interactively, warns about uncommitted git changes and
  stops at the first conflict. Both are long, multi-project or multi-step reviews the CLI already gives.

## Errors
An error is `{ "error": <word>, "message": <escaped text>, "cli": {"code": 1, "meaning": "error"} }`.

| Status | Words |
|---|---|
| 400 | `bad-request`, `invalid-name`, `invalid-version`, `no-sources`, `duplicate-source` |
| 401 | `unauthorized` |
| 403 | `forbidden`, `denied-path` |
| 404 | `template-not-found`, `version-not-found`, `fragment-not-found`, `not-registered`, `not-listed` |
| 409 | `missing`, `not-managed`, `not-applied`, `not-conflicted`, `markers-left`, `unreadable`, `template-exists`, `fragment-exists`, `conflicting-fragment`, `variable-clash`, `entry-clash`, `not-kept`, `overlapping-fragments`, `shared-fragment`, `occupied`, `detached-head`, `plan-changed`, `library-changed`, `unsaved-changes`, `no-draft`, `draft-unreadable` |
| 413, 415 | `too-large`, `unsupported-media-type` |
| 422 | `library-error`, `nothing-to-copy`, `plan-refused` |
| 500 | `history-broken`, `registry-unreadable`, `library-unreadable`, `write-failed` |
