---
covers: [crates/server/src/api/author.rs, crates/server/src/api/author/**, crates/server/src/api/editable.rs, web/src/lib/api/author-types.ts]
reviewed: 2026-11-05
---
# The template editor's API

The server reads a local template for editing, checks a draft, and stores a new or edited one as one library commit,
through the core's authoring plan (TSK-084, TSK-093; REQ-004, ADR-019; the plan:
`../../core/library/writes/authoring.md`). The
contract's words for it: `docs/api/README.md`, Author.

## Operations
| Operation | Route | Code |
|---|---|---|
| `getTemplateForEditing` | `GET /templates/edit?name=` | `api/editable.rs` |
| `saveTemplate` | `POST /templates/edit` | `api/author.rs` (`plan_template_edit`) |
| `createTemplate` | `POST /templates/new` | `api/author.rs` (`plan_new_template`) |
| `checkTemplate` | `POST /templates/check?save=new\|edit` | `api/author/check.rs` (either planner) |

`api/author/request.rs` reads the body into the core's `AuthorRequest` (entries `link`, `written`, `kept`; variables
as a list, a name twice is `bad-request`); `api/author/entry.rs` turns the plan's entries into the answer's
(`Placement`: fragment, `ownPath`, target, merge type, `render`, marks), shared by the read and the writes.

## How it is built
- **Marks on the read** come from `plan_template_edit` of the template unchanged (every fragment `Kept`), not from a
  second walk over the fragments: the read marks exactly as a save will. So a template the core cannot plan (a
  missing link or fragment, a cycle) is refused on the read too (`422 library-error`), as `previewTemplate` is.
- **The check** (TSK-093, ADR-019 §4) runs the save's own steps, `checked` (body, name, denylist) and `plan`
  (staleness, the core's plan), and answers `authored` with the commit checked: one marking rule and one order of
  refusals, so a check cannot answer what the save would not. It takes no write lock (the library is read at one
  pinned commit). Not found by a check: the store's `unsaved-changes` (uncommitted user work), which only
  `store_template` sees. The contract describes both answers with one schema, `Authored` (TSK-095), as the web UI
  does (`type CheckedTemplate = Authored`): a field added to the save's answer is the check's too.
- **Staleness first.** The writes compare `readAt` with the library's commit before planning: a plan over a
  library that moved on could refuse for a reason the page never saw (the name taken meanwhile, a kept fragment
  gone). `store_template` checks it again under the write lock.
- **Order:** body (`bad-request`), `check_name` (`invalid-name`), denylist (`denied-path`), staleness, the core's
  plan (`refusal::authoring`), the store (`refusal::writing`). `authoring` matches `AuthorError` exhaustively, so a
  new variant fails to build there; an `EntryProblem` (an unsupported merge type among them, TSK-101) is part of a
  `LibraryError` and falls into `library`'s wildcard, `422 library-error`. The lock is taken after the checks that
  read no library. A check's `save` query parameter is read before the body (both `bad-request`).
- **Denylist:** content is withheld on the read, and refused on a write, when either the fragment path or the
  target is denylisted. A `kept` entry carries no content, so a template with a `.env` fragment stays editable.
- `ownPath` is the fragment path below `<name>/`; a fragment kept elsewhere (a hand-made template's) has none. The page
  sends it back as `kept` while its content is unchanged; changed content is `written` below `<name>/` and the
  original stays where it is (ADR-019 §1, `../../web-ui/template-editor/sending.md`).
- The answer's `written` lists only files whose bytes or mode changed (the plan's `writes`); `change: unchanged`
  answers the current commit.

The stub: `stub.md`. See `../api-writes.md`, `../server-tests.md`, `../local-security/README.md`.

## Pages here
| Item | What it covers |
|---|---|
| `stub.md` | What the contract stub repeats of the editor's operations, and what it does not |
