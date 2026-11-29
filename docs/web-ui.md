# Web UI

The web UI in `web/` is a Svelte 5 + CodeMirror 6 single page, a client of the local server's API
(`api/openapi.yaml`, prose in `api/README.md`). Release 0.1: browse the library, open a template and its
fragments, preview the flattened template, compose a new template (since 0.3: following or copying each source); list the registered projects,
open a project's status, its local diff and its incoming changes, and resolve a conflicted file in a merge view.
Since 0.7: a project's templates and own layer, and its draft with each line marked by where it comes from.
Since 0.8: a template's released versions, each read-only at its own address, and the clash warning of a project's
incoming changes and draft.

## Look
The page follows the system's light or dark setting (`prefers-color-scheme`); there is no switch in the page. Text,
links, buttons, code, and the editors' text and line numbers meet WCAG AA contrast in both themes
(`web/tests/ui-contrast.test.ts`). Text is set in Geist and code, editors and paths in Geist Mono (SIL OFL 1.1):
Latin subsets built into the page and served by ctxm itself, nothing loaded from elsewhere. The system fonts stand in
for a file that is loading or fails to load. A managed file's state shows as a coloured badge with its word
(`conflicted`, `modified`, `unchanged`, `missing`, `unreadable`) once a screen uses the badges (0.2).

## Finding your way
Every screen sits in one frame. The sidebar holds **Library**, **Projects** and **Compose**, with the section of the
screen shown highlighted. Above the screen, a breadcrumb shows the way to it (for example `Projects › game ›
CLAUDE.md`, a project by the last part of its path, the whole path as the part's tooltip); each part is a link that
opens its screen. The page fills the window, the sidebar at its left edge. In a window narrower than about 640 px
the sidebar becomes a row on top; the page never scrolls sideways, a wide screen scrolls inside its own area. Tab
reaches every part of the sidebar and the breadcrumb, Enter opens it.

**Library** and **Projects** each have a filter box: the list narrows as you type part of a template's name or a
project's path, as the name is shown (`202e` finds `invoice\u{202e}exe.md`), case ignored. When nothing matches the
screen says so; *Clear the filter* or Esc in the box shows all again.

**Library** (beside its filter, with *List* and *Outline*) and **Compose** (at the head of its *Templates* card) each have a *Sort templates*
choice: *Name A–Z*, *Fewest inherited first* (the default: bases first) or *Most inherited first*. A template's count is every
template it inherits from: its direct links, the templates it was forked from and the templates reached through a
link, each template once. A template whose `template.toml` cannot be read counts 0 and comes after the other 0s in
both directions; templates with the same count are in name order. The filter keeps the sort. Each screen has its own
choice, and neither is remembered: a reload or a new visit starts at *Fewest inherited first* again.

Keyboard shortcuts, one key each, never while the focus is in a field or an editor and never with Ctrl, Alt or Cmd:

| Key | What it does |
|---|---|
| `l` / `p` / `c` | Open Library / Projects / Compose |
| `f` | Focus the filter (on a screen without one: Projects' on the project side, the Library's elsewhere) |
| `?` | Show or hide the list of shortcuts (also the sidebar's *Shortcuts* button); Esc hides it |

Leaving Compose, a description being edited or the template editor with changes not saved asks first, whichever way
you leave: *Stay* (focused; also Esc) keeps the screen and your changes, *Leave without saving* drops them. While it
asks, the shortcuts rest; `f` focuses the filter once you have left. A reload or closing the tab gets the browser's own
question. Nothing asks once the changes are saved or cancelled. Staying after the browser's back button puts the
screen's address back as a new entry.

## Library and compose
- **Library** says where the library is and shows each template as a card: its name (one click opens it), the
  first line of its description (as text), a `copy` badge for a template made by copy, and a `problem` badge with
  the reason for one whose `template.toml` cannot be read. *New template* and *Compose a template* are the screen's
  actions.
- What a template **inherits from** shows on its Library card (under the description, names as text) and on its
  page (a card after *Description*, each name opening that template's page; a broken link or a loop is said there).
  It has two sections, each opened and closed by its heading (Tab, then Enter or Space); a section with nothing in
  it is left out:
  - *Inherits directly from*, open at first: the templates it links, and the ones it was forked from, each of those
    with a `forked` pill and the commit it was forked at (`at <commit>`).
  - *Inherits indirectly from*, closed at first: the templates reached through a link, each with `via <name>`, the
    direct link it comes through.

  A template reached both ways is listed once, as direct; a name the library does not hold says
  `(not in the library)`. Each card opens and closes its sections on its own, and nothing is kept across a reload.
  The filter matches a template's own name only, not the names it inherits from.
- The Library's switch beside its filter shows the templates four ways: *List* (the cards), *Outline*, *Graph* and
  *Network*. The chosen one is marked (and announced as pressed), Tab and Enter or Space pick one, and in a narrow
  window the four wrap onto a second line. Each visit starts on *List*. The sort shows with *List* and *Outline*,
  which list templates in an order, and not with *Graph* and *Network*; the filter and the sort stay as they are
  when you switch.
- The **outline** shows who inherits from whom as an indented list:
  - bases (templates that inherit from nothing), missing templates and templates whose `template.toml` cannot be
    read at the top; each template under every template it links, the same way and with everything under it each
    time (a template with two parents reads alike under both);
  - a template forked from another under its source with the `forked` pill; a missing template as plain text, "not
    in the library"; a link loop shown once at each place it is reached from (never repeated without end), each
    template on it with its problem;
  - each line with templates under it has a toggle (Tab, then Enter or Space) that folds and unfolds them; all start
    unfolded and nothing is remembered; a template shown at two places folds at each on its own; a name (click, or
    Tab and Enter) opens its page and is underlined only while the pointer is over it or it has focus;
  - templates under one line, and the top line, follow the sort choice; the filter keeps each matching template with
    the path from its base above it and hides the rest.
- The **graph** draws the whole library in layers. A legend above it says what it shows:
  - a box per template; Tab reaches it, Enter or a click opens its page, and its tooltip holds the whole name and
    any problem;
  - a solid arrow from a template to each template it links, in neutral grey, and a dashed line labelled "forked" to
    each template it was forked from, drawn with its open arrowhead and label in the accent colour of the `forked`
    pill (they differ by line and word too, never by colour alone);
  - bases (templates that inherit from nothing) on the top row; every other template sits below all it inherits
    from;
  - a red border and a `problem` badge on a template with a problem: a missing link, or a loop (every template on
    the loop and every one linking into it);
  - a dashed box saying "not in the library" for a template that is linked or forked from but missing, one row
    above the highest template naming it; it does not open;
  - the filter dims, rather than hides, the boxes that do not match and every line with an end that does not match.
- The **network** draws the same templates and lines with the graph's marks, a legend above it, but placed by
  forces instead of layers: templates joined by a line pull together, all templates push apart. It settles in a short opening
  animation, or at once when the system asks for less motion. It opens the same way every visit for the same
  library. Drag a box to move it; the others follow, and a reload puts everything back. A click (not a drag), or Tab
  and Enter, opens a template's page; Tab goes through the boxes in name order. The filter dims as in the graph, and
  a large network scrolls inside its own area.
- A **template** lists its entries: a link to another template, or a fragment with the file it targets, its merge
  type and, when its variables are filled in, `rendered` (*Edit template* opens the editor, below); then its
  variables. *Preview flattened* and *Compose a template* are its actions. The **preview** is a table of the
  entries in the order they apply, which scrolls inside its card in a narrow window.
- A template's **description** shows rendered, as a Markdown preview (below). *Edit* shows its raw text in an
  editor (hidden characters as `\u{X}`, long lines wrapped, Tab leaves it); *Save* stores it as one library commit
  and shows it rendered; *Cancel* keeps the old text. A save after the library changed (another page, the CLI, a
  commit) is refused with the server's word and message and the editor keeps your text; open the template again to
  read the new description.
- A **fragment** is read-only, its long lines wrapped (one line number each): an executable file is marked
  `EXECUTABLE`, a denylisted one says its content is withheld. A Markdown file (`.md`, `.markdown`) has an
  *Original* / *Preview* switch: it opens on its text, and *Preview* shows it rendered (headings, lists, code
  blocks, tables, links). The preview shows markup written in the file as text, keeps only `http`, `https` and
  `mailto` links (each opens in a new tab; any other stays as written), shows an image as its alt text without
  loading it, and shows hidden characters as `\u{X}`. On a wide window its text (and a description's) stops at
  about 80 characters a line, at the left edge; tables and code blocks use the whole width.
- **New template** (the Library's action) and *Edit template* (on a template's Entries) open the **template editor**
  (REQ-004): a new template's name, the description (Markdown, *Write* / *Preview*), and its files and links in the
  order they apply. *Add a file* adds a file: its target in the project, its path in the template's folder (empty:
  the target's path), its merge type (or the target's default), *Render*, and its content in the editor, with
  *Write* / *Preview* when the target is a Markdown file. *Remove* drops a file or a link. A link is kept as it is.
  A file of a hand-made template kept outside the template's folder can be changed too: its changed content is
  written into the template's folder (at its path, or the target's) and the original stays where it is (ADR-019
  §1). A file whose content cannot be written here stays as it is and says why: a withheld (denylisted) one, a
  binary one, a directory. A moment after each change the server checks the
  draft without saving it: a file that can run code shows `!! CAN RUN CODE:` with the reason, and a draft the save
  would refuse says so with the server's word (a new template is checked once it has a name). *Save* stores the
  whole template as one library commit and opens it; a refusal (a library changed since the editor opened, a bad
  name, target or merge type, uncommitted work in the library) shows the server's word and message and keeps
  everything typed. *Variables* lists the template's variables with their defaults, which a file with *Render* fills
  in: *Add a variable*, change a name or a default (a default may span lines), *Remove*. A name must be letters,
  digits and `_`, not start with a digit, not be `project` or a word like `true`, and be given once; otherwise the
  field says why, and *Save* shows `invalid-variable`, keeps everything typed and sends nothing. Leaving the editor
  drops unsaved changes without a word.
- **Compose** asks for the name, the sources in order and an optional description, then shows what will be stored
  before it sends anything; a refusal shows the server's word and message and keeps the review open.
  - Order the sources by dragging a source's ⋮⋮ handle, or with the keyboard: focus the handle, Space to pick the
    source up, the arrow keys to move it, Space to drop it (Escape puts it back). Each move is announced.
  - Each source has **Follow source template changes**, off when added: on, the new template follows the source's
    later changes; off, it gets its own copy of the source's files. A copied and a followed source that set the same
    variable, or the same file from the same fragment, are refused with both names (`variable-clash`,
    `entry-clash`).
  - The description is Markdown, with *Write* / *Preview*; it is stored with the template and shown on its screen.
- Names show as the server escapes them (`game\u{a0}art`), never interpreted; a long name wraps, every space kept.

## Projects and resolving
- **Projects** shows every registered project as a card with its path, its templates and a summary of its files'
  states (`1 conflicted`, `clean`, ...); a folder that is gone is marked `missing` and does not open. A project
  shows its applied templates in the order they apply and every managed file's state as a coloured badge with its
  word (`conflicted`, `unchanged`, `modified`, `missing`, `unreadable` with its reason); conflicted files come first,
  are counted and stand out, each with a *Resolve* button. Each file says what writes it: with several templates or
  an own part, under *Written by*, its templates in order and "the project's own" when the project's own layer writes
  it too (`game-code, nix, the project's own`); a project with one template and no own part shows that template under
  *Template*, as before.
- **Draft** (since 0.7) is offered on a project's page when the project has a draft (`ctxm draft`). Read-only, it
  shows what `ctxm draft show` shows: the draft's templates in order and its own files, a note when the library
  changed since the draft was made (with both commits), and every file applying it would write, with its change,
  `EXECUTABLE`, `CONFLICT`, the code-running marks and "kept as it is; no longer managed" for a file a dropped
  template or own part leaves behind. *Show* opens a file: each line with where it comes from in words (a template's
  name, "the project's own", or "already in the file"; a tinted badge, never colour alone), then its difference to
  the file on disk. A denylisted file's content stays withheld. The screen names the command that applies exactly
  this plan (`ctxm apply --yes <plan>`); making, changing and applying a draft stay with the CLI. Opened for a
  project without a draft, it says so. Diffs mark added and removed lines with a green or red bar as well as a
  tint, in light and dark.
- **Local diff** and **Incoming changes** are read-only: the diff lines as `ctxm diff` and `ctxm diff --incoming`
  print them, the update's review with `EXECUTABLE`, `CONFLICT` and every code-running mark (`!! CAN RUN CODE: ...`),
  and the command that applies exactly that plan (`ctxm update --yes <plan>`, run in the project's folder). A
  denylisted file (`.env`, `*.key`, ...) says its content is withheld and where to see it.
- **Resolve** opens a conflicted file in CodeMirror's merge view: the result on the left (the file on disk with its
  markers, editable; a chunk's arrow takes the template's version), the template's side on the right. Ctrl+Z
  undoes an edit or a taken chunk, Ctrl+Y or Ctrl+Shift+Z redoes it (Cmd on a Mac). The result
  keeps the file's line endings as the core does: an untouched line keeps its own (also once an undo restores it),
  every line break typed, pasted, inserted by an input method or taken from the template's side is the file's style
  (that of its first line break), and a lone CR stays a character (shown `\u{d}`). Each line, marker lines
  included, shows on its own whatever its ending. A long project path in the heading wraps. *Review the resolution* asks the
  server for the review (`planResolution`): the change, `EXECUTABLE`, the code-running marks and the diff.
  *Confirm and resolve* then sends `resolveConflict` with that review's plan identifier; the project's status follows, the file no longer conflicted, as `ctxm status` sees it. A refusal (for example `plan-changed`
  when the file changed since the review) is shown by its word; nothing is written, and *Review again* makes a new
  review. A file deleted here while the template changed it can be written again or kept deleted. A denylisted or
  non-UTF-8 file is resolved in the user's editor and `ctxm resolve`.
- Apply, update, unapply and drafts stay with the CLI; the UI sends no other write.

## Build output (for the server)
`scripts/build.sh` builds it before the Rust workspace, into `web/dist/`:

| File | What it is |
|---|---|
| `web/dist/index.html` | The page, served at `/`. No inline script or style. |
| `web/dist/assets/index-<hash>.js` | The one script, referenced as `/assets/...` (same origin). |
| `web/dist/assets/index-<hash>.css` | The one stylesheet, referenced as `/assets/...`. |

What the server (`ctxm serve`, `crates/server`) does with them (its CSP is in `api/README.md`, Security):
- Embeds every file of `web/dist/` into the `ctxm` binary when it is compiled (`crates/server/build.rs`), so the
  binary needs no file beside it. `cargo build` without the UI built first gives a binary without a UI; `ctxm serve`
  then says so and `/` answers 404.
- Serve `index.html` for `/` with the CSP header and `X-Frame-Options: DENY`, after replacing the placeholder
  `__CTXM_CSP_NONCE__` (in `<meta name="ctxm-csp-nonce" content="__CTXM_CSP_NONCE__">`, the only occurrence) with
  the response's nonce, new for each response. The UI hands that nonce to CodeMirror, whose style elements carry it.
- Serve `assets/*` as they are, for `GET` only. Every response, page and assets included, has `Cache-Control:
  no-store`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`, and is refused with 403 for a
  `Host` or `Origin` that is not the server's own.
- The CSP's `style-src` has no `'unsafe-inline'`. CodeMirror (`@codemirror/view` 6.43, `@codemirror/merge` 6.12)
  sets its inline sizes (tab size, gutter heights, the merge view's spacers and arrows) through the DOM's style
  properties (`style.cssText`, `style.height`), which the CSP does not block; only `style` attributes in markup or
  set with `setAttribute` are. Its style sheets are mounted with the nonce. Checked in Chrome against `ctxm serve`
  (TSK-020): opening, editing and resolving in the merge view reported no CSP violation, while a `style` attribute
  set with `setAttribute` on purpose was reported and blocked. `scripts/browser-check.sh` repeats this in the flake's
  Chromium (`scripts.md`, The browser check).
- The UI's address is `http://127.0.0.1:<port>/#token=<64 hex digits>`. The UI reads the token once, keeps it in
  `sessionStorage`, removes the fragment from the address bar, and sends it as `Authorization: Bearer` on every
  `/api/v1` request; it makes no other request (`web/scripts/check-dist.mjs` checks the build for this).
- Every screen has its own address in the fragment, so the server still serves only `/`: `#/library`, `#/compose`,
  `#/new-template`, `#/projects`, `#/template/<name>` (`/preview`, `/edit`, `/version/<version>`), `#/fragment/<path>`,
  `#/project/<path>` (`/local-diff`, `/incoming`, `/draft`, `/conflict/<file>`). `#/template/<name>` is the template
  as the library holds it now; `/version/<version>` is one of its releases, read-only, as the page's *Version*
  selector opens it. Each name is one percent-encoded segment (`/` is `%2F`). Back,
  forward, reload and bookmarks keep the screen while the server and the tab are the same; the token is never part
  of an address.
  The UI has no Back button of its own: the ways back are the browser's back button, the sidebar and the breadcrumb.
  An address that names nothing (or a template, project or file that is gone) says so and offers Library and
  Projects.

`scripts/build.sh` fails when the built page breaks the CSP: an inline script or style, a URL outside the page's
origin, a `data:` URL in the stylesheet, a network API other than the API client's `fetch`, or a missing nonce
placeholder.

## Checks
All run through the scripts, inside the dev shell (`scripts.md`):

| Script | Web step |
|---|---|
| `scripts/build.sh` | `vite build` into `web/dist/`, then `web/scripts/check-dist.mjs` |
| `scripts/lint.sh` | `biome ci` (format and lint), `svelte-check` (TypeScript and Svelte warnings fail), no `{@html}` or HTML-parsing DOM call in `web/src/` |
| `scripts/test.sh` | `vitest run`: unit and component tests in `web/tests/` against the contract stub |
| `scripts/format.sh` | `biome check --write` in `web/` |

## Dependencies
npm packages are pinned by `web/package-lock.json`. The dev shell fetches exactly those (their URLs and integrity
hashes in the lock) through Nix, and `scripts/` link `web/node_modules/` to them; npm never installs. Run no
`npm install` in `web/`.

To add or update a package:
1. `cd web`, then `nix develop .. -c npm install --package-lock-only <package>@<range>` (with `-D` for a tool), so
   the flake's pinned Node and npm edit the lock. This changes only `package.json` and `package-lock.json`.
2. Leave the dev shell if you are in one, then run any script: entering the shell again builds the new packages. A
   script run in a shell entered before the lock changed stops and says so.
3. Name the dependency in the task's submission (ADR-012).

## Manual check against the contract stub
`web/stub/` answers every operation from the examples in `api/openapi.yaml`, plus its own cases: hostile
names (an RLO, a zero-width space, markup), a fragment with an RLO, ZWSP, NBSP and NUL in its content, a withheld
`.env` fragment, and refusals for compose. On the project side: `/home/me/game` (a conflicted `CLAUDE.md`, an
update incoming) and `/home/me/old-poc` (missing) as the examples show them, `/home/me/shooter` (game-code and nix,
own files, and a draft whose library moved since: the contract's `severalTemplates` and `addingNix` examples, plus a
line of a linked template, hostile content and a withheld `.env`), and a project whose path holds a ZWSP,
an NBSP and an RLO with four conflicted files: one with an RLO in its name and hostile content, a denylisted
`.env`, a deleted `check.sh` the template changed, and `crlf.md` (CRLF lines, LF marker lines as the core wrote
them before TSK-048, a lone CR; an LF template). Resolutions are reviewed and written in memory, with the server's refusals
(`markers-left`, `plan-changed`, `denied-path`, ...). Of the templates only `rust` is released, at 2.1-b, 2.1-a and
2.0 (the contract's `several` example of `listTemplateVersions`); each of its versions opens on the template's page
(the stub also answers `previewTemplate` at a version, which no screen asks for), and a read at a version is
refused as the server refuses it (an undeclared parameter, a `.git` name, a version outside the grammar, then a
version the template has no release of). `/home/me/shooter`'s incoming changes
and draft show the clash warning of the contract's `twoVersions` examples, plus a group of hostile names of the
stub's own. The tests use it; so does the Vite dev server:

1. `nix develop`, then `scripts/test.sh` once (it links `web/node_modules/`).
2. `cd web && node_modules/.bin/vite`
3. Open `http://localhost:5173/#token=` followed by any 64 hex digits (for example 64 times `a`).

The stub's Markdown fragments (`rust/CLAUDE.md` and the like) hold the hostile content above. Its template
`markdown` holds the two Markdown samples (`MARKDOWN_FILE`, `HOSTILE_MARKDOWN` in `web/stub/examples.ts`):
`markdown/RULES.md` with every block a preview renders, `markdown/HOSTILE.md` with hostile markup. Open either from
the template's fragments and switch to *Preview*.

The stub keeps composed templates and resolved conflicts until the dev server stops. Without a token the page says
to open the address `ctxm serve` printed; a token the server refuses shows its `unauthorized` message.
