---
covers: [web/src/views/LibraryScreen.svelte, web/src/views/TemplateScreen.svelte, web/src/views/PreviewScreen.svelte, web/src/views/FragmentScreen.svelte, web/src/views/ComposeScreen.svelte, web/tests/library-look.test.ts]
reviewed: 2026-11-09
---
# Library screens in the look of 0.2: gotchas

What broke while the library screens were restyled (TSK-058): promises, tables, snippets and the Chrome check. The
screens themselves: `README.md`.

- **A second `{#await}` on one promise needs its own catch.** The header and the body both await the screen's
  call; an `{#await p then x}` without `{:catch}` is an unhandled rejection in Vitest when the call fails, and an
  empty `{:catch}` is a Svelte "empty block" warning (`scripts/lint.sh` fails). The header awaits
  `p.catch(() => null)` instead and shows nothing for `null`; the body's `ErrorBox` shows the error.
- **`overflow-wrap: anywhere` in a table** (a `Card` body sets it) makes the auto layout shrink columns to one
  character: tall rows, headers broken per letter. The preview's table sets `overflow-wrap: normal`.
- A Biome-formatted `{#snippet}` takes three lines, so a `Card` with a header costs three more than one without.
  ComposeScreen keeps its source list and description in `lib/compose/` (TSK-073, `../../compose/README.md`) to stay
  under the 200-line limit.
- Checked in Chrome on the Vite dev server (`docs/web-ui.md`) at 1280 and 400 px, light and dark: no sideways
  scroll on any library screen, the hostile templates' screens included. To load the page again after a screen
  changed the address, navigate to `about:blank` first: the token address alone is a hash change only.
- **Reviewing a restyle:** compare the API calls (`context.api.*`), the `context.open` targets, and the button texts
  and `aria-label`s before and after; the markup around them may change freely.
