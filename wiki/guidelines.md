# Wiki guidelines

The wiki holds the project's current engineering rules and knowledge: what code must do, how it is built, and how to
work on it. Requests, plans and releases live in `ctxm/` (`ctxm/README.md`); `records/` and `agents/` are the archive up to
release 0.7: read them, cite their REQ- and ADR- ids, add nothing. Commands stay in `docs/` and `scripts/`. Pages
link to them, never copy them. The librarian keeps the wiki (`.claude/agents/librarian.md`); the roles are in
`CLAUDE.md`.

## Layout
- `wiki/guidelines.md` is this page, `wiki/pages/` the wiki, and `wiki/archive.md` the list of pages taken out.
- `pages/` follows the hexagonal architecture. Cross-cutting folders sit at its root: `architecture/`,
  `development/` and `testing/`. Each area of the product (for example the core's format handlers, the history, the
  CLI, the server, the web UI) gets a folder once a task builds it.
- `pages/architecture/glossary/` holds the project's terms and their retired names (nested under `architecture/`, to keep the root of `pages/` within the item limit).
- Every folder has a `README.md`: what the folder covers, and one line per item in it. The folder READMEs are the
  wiki's index and `wiki/pages/README.md` is its top.
- Names: lowercase words joined by hyphens, `.md`.

## Limits
- **Rule (REQ-004 §2.4; owner, 2026-11-01: "adopt the librarian's rule"):** the first sentence under a page's title
  is a one-sentence summary of the page.
- **Rule (REQ-004 §2.4; owner, 2026-11-01):** a page at the word limit is split into pages before any fact is
  trimmed; trimming is for wording, not for facts.
- A page has at most 600 words (`wc -w`, front matter included). A longer page becomes a folder of the same name:
  `development/rust.md` becomes `development/rust/README.md` (the overview) and one page per subsection.
- A folder has at most 10 items, its `README.md` included. More become subfolders.

## Pages
Each page starts with:
```
---
covers: [the code paths or globs the page describes]
reviewed: YYYY-MM-DD
---
```
- What code must do is written as a rule line with its source:
  `- **Rule (ADR-003):** an apply never overwrites a file with local edits without a 3-way merge.`
  Everything else is description.
- A rule is added, changed or removed only with the owner's approval (a requirement, an ADR, or the owner's word in
  a recorded discussion in `ctxm/discussions/`), and its source names it. Moving or rewording a rule without changing what it requires is fine.
- The reviewer changes no page; the wiki is never evidence that a change works.

## Doc maps
Before a request set is planned, the librarian writes its doc map (`ctxm/requests/<REQ>/doc-map.md`): the pages
that matter per requirement, what is missing, and the pages the work will create. Finished requests and their doc
maps are history and are not edited when a page is archived or moved.

## Splitting
A full folder is split only when a page needs the room. References to the old `agents/` scripts stay as they are.

## Checks
`scripts/check-wiki.sh` checks the limits, the front matter and that every folder has a README. A page that does not
open with a one-sentence summary fails the check
(`pages/development/wiki-pages.md`).
