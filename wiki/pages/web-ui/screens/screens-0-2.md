---
covers: [web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/src/views/FragmentScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/library-look.test.ts]
reviewed: 2026-11-05
---
# The screens in the look of 0.2 (REQ-002 §2.2)

The building blocks are in `look.md`, the frame in `shell.md`. Split by side: the library side is below, the
project side (projects, project, diffs, incoming, merge view) in `screens-0-2-projects.md`.

## Library
Restyled in TSK-058: library, template, preview, fragment, compose. Same API calls and writes as 0.1.

- Every screen's title is a `PageHeader`; its actions sit in the header: Library's *New template* (primary, TSK-085)
  and *Compose a template*, a template's *Preview flattened* (primary) and *Compose a template*. The template's
  actions show only once `getTemplate` answered, as 0.1 showed *Preview flattened*. Its *Edit template* sits in the
  *Entries* card's header (`../template-editor/README.md`).
- Library shows each template as a `Card` (`aria-label` "template <shown name>") in a grid, the name a `link`
  Button; `copy` and `problem` are `Badge`s, the problem's reason stays in `.problem`. A template's entries carry
  a `Badge` for their kind, merge type and `rendered`; the preview's table sits in a card and scrolls inside it.
- Names in these screens wrap anywhere (`Shown` with `wrap="anywhere"`, titles by `PageHeader`; the one rule is in
  `look.md`, Where a name wraps): every space is kept, and a long hostile name no longer widens the screen. The
  preview's table leaves `wrap` off, so its names stay on one line and its columns readable.
- Variables (template, preview) are a `dl.variables` grid, `fit-content(40%) minmax(0, 1fr)`: a long name wraps at
  40% and leaves its default the rest; `max-content` squeezed the default to 0 px (DEF-004),
  clipped inside the card: a page `scrollWidth` check misses it, so look at the columns or a screenshot.
- A template's description (TSK-074) is a *Description* card above its entries, rendered with Edit; a library
  card shows only its first line, as text (`../description.md`).
- The fragment's viewer (`CodeView`) wraps long lines (`EditorView.lineWrapping`, display only, TSK-065): one
  line number per real line, no sideways scroll. The merge view and the diffs do not wrap.
- A Markdown fragment's file shows through `MarkdownFile` (TSK-071): an *Original* / *Preview* switch over that
  viewer and the rendered preview (`../markdown.md`). Any other file keeps `CodeView` alone.

### Gotchas
- **A second `{#await}` on one promise needs its own catch.** The header and the body both await the screen's
  call; an `{#await p then x}` without `{:catch}` is an unhandled rejection in Vitest when the call fails, and an
  empty `{:catch}` is a Svelte "empty block" warning (`scripts/lint.sh` fails). The header awaits
  `p.catch(() => null)` instead and shows nothing for `null`; the body's `ErrorBox` shows the error.
- **`overflow-wrap: anywhere` in a table** (a `Card` body sets it) makes the auto layout shrink columns to one
  character: tall rows, headers broken per letter. The preview's table sets `overflow-wrap: normal`.
- A Biome-formatted `{#snippet}` takes three lines, so a `Card` with a header costs three more than one without.
  ComposeScreen keeps its source list and description in `lib/compose/` (TSK-073, `../compose.md`) to stay under the
  200-line limit.
- Checked in Chrome on the Vite dev server (`docs/web-ui.md`) at 1280 and 400 px, light and dark: no sideways
  scroll on any library screen, the hostile templates' screens included. To load the page again after a screen
  changed the address, navigate to `about:blank` first: the token address alone is a hash change only.
- **Reviewing a restyle:** compare the API calls (`context.api.*`), the `context.open` targets, and the button texts
  and `aria-label`s before and after; the markup around them may change freely.
