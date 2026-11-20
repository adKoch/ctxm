---
covers: [web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/src/views/FragmentScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/library-look.test.ts]
reviewed: 2026-11-17
---
# The screens in the look of 0.2 (REQ-002 §2.2)

The building blocks are in `../look/README.md`, the frame in `../shell.md`. Split by side: the library side is here, the
project side (projects, project, diffs, incoming, merge view) in `projects.md`.

## Library
Restyled in TSK-058: library, template, preview, fragment, compose. Same API calls and writes as 0.1.

- Every screen's title is a `PageHeader`; its actions sit in the header: Library's *New template* (primary, TSK-085)
  and *Compose a template*, a template's *Preview flattened* (primary) and *Compose a template*. The template's
  actions show only once `getTemplate` answered, as 0.1 showed *Preview flattened*. Its *Edit template* sits in the
  *Entries* card's header (`../../template-editor/README.md`).
- Library shows each template as a `Card` (`aria-label` "template <shown name>") in a grid, the name a `link`
  Button; `copy` and `problem` are `Badge`s, the problem's reason stays in `.problem`. A template's entries carry
  a `Badge` for their kind, merge type and `rendered`; the preview's table sits in a card and scrolls inside it.
- Names in these screens wrap anywhere (`Shown` with `wrap="anywhere"`, titles by `PageHeader`; the one rule is in
  `../look/README.md`, Where a name wraps): every space is kept, and a long hostile name no longer widens the screen. The
  preview's table leaves `wrap` off, so its names stay on one line and its columns readable.
- Variables (template, preview) are a `dl.variables` grid, `fit-content(40%) minmax(0, 1fr)`: a long name wraps at
  40% and leaves its default the rest; `max-content` squeezed the default to 0 px (DEF-004),
  clipped inside the card: a page `scrollWidth` check misses it, so look at the columns or a screenshot.
- A template's description (TSK-074) is a *Description* card above its entries, rendered with Edit; a library
  card shows only its first line, as text (`../../markdown/description.md`).
- What a template inherits from (TSK-132) is an "inherits from" section under a card's description and an
  "inherits from" card on its page, each split into *Inherits directly from* (open) and *Inherits indirectly from*
  (closed) that open and close on a click (TSK-135, `../../lineage/README.md`).
- Library's cards are sorted fewest inherited first (the default), most inherited first or by name A–Z, chosen
  beside the filter (TSK-137, TSK-143, `../../lineage/sorting.md`).
- *List* / *Outline* / *Graph* / *Network* beside the filter switches the cards for another view of the whole
  library; the sort shows with List and Outline only, and every visit starts on the list (TSK-138, TSK-147,
  `../views/library.md`).
- The fragment's viewer (`CodeView`) wraps long lines (`EditorView.lineWrapping`, display only, TSK-065): one
  line number per real line, no sideways scroll. The merge view and the diffs do not wrap.
- A Markdown fragment's file shows through `MarkdownFile` (TSK-071): an *Original* / *Preview* switch over that
  viewer and the rendered preview (`../../markdown/README.md`). Any other file keeps `CodeView` alone.

Gotchas of the restyle: `library-gotchas.md`.
