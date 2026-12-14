---
covers: [web/src/App.svelte, web/src/views/PreviewScreen.svelte, web/src/lib/template-page/PresetSelector.svelte, web/src/lib/template-page/preset-focus.ts, web/src/lib/template-page/TemplatePresets.svelte, web/src/lib/routes.ts, web/src/lib/routes-lookup.ts, web/src/lib/navigation.ts, web/tests/presets-screens.test.ts]
reviewed: 2026-12-14
---
# Presets on the Template and Preview screens (REQ-014)

How format-2 templates list their available presets on the Template screen and let the user combine presets on the
Preview screen (`apply-with-presets`), reading from contract 0.8.0 (`../../../server/draft-api.md`).

## Template screen (`TemplatePresets.svelte`)
- When `Template.presets` is non-empty, `TemplateScreen.svelte` renders a **Presets** card after Entries.
- Each preset is keyed by `preset.name.raw` and displays its name (`Shown`), source badge (`library` in info tone or
  `template` in accent tone — always with its word, never colour alone), optional description (`Shown`, plain text),
  and variables (`dl.variables`).
- Templates with no presets omit the card. Released versions render the same read-only card from `Template.presets`.

## Preview screen (`PreviewScreen.svelte`, `PresetSelector.svelte`)
- **Address.** Without presets the address stays `#/template/<name>/preview`. With one or more presets selected in
  order it is `#/template/<name>/preview/presets/<p1,p2>` (`routes.ts`: `previewAddress`, `previewRoute`;
  `routes-lookup.ts` preserves `presets` on the `Screen`). `App.svelte` forwards `presets={current.presets}` to
  `PreviewScreen` (matching `TemplateScreen`'s `version={current.version}`), so preview views never read
  `window.location.hash` directly. Direct navigation, reload and browser Back/Forward keep the selected presets.
- **Selector.** `PreviewScreen.svelte` reads `getTemplate(name.raw)` for available presets and calls
  `previewTemplate(name.raw, undefined, selected)` with `preset=`. When `available` is non-empty, `PresetSelector`
  renders a `<fieldset>` of labelled native checkboxes (keyboard Tab/Space, visible focus ring), each with its name,
  source badge and optional description. Checking appends the preset so selection order is preserved; unchecking
  removes it. When presets are active, the card shows `Applied order:` and a **Clear presets** button.
- **Focus (web-ui rule 11).** Toggling a preset opens the new preview address and mounts a fresh screen.
  `preset-focus.ts` (same pattern as `versions/selector-focus.ts`) records the toggled preset (or `FIRST_PRESET` after
  clearing) via `context.open`'s `then`, restoring focus on mount unless the user moved it meanwhile.
- **Rendered and unrendered targets.** Each row of the Entries table shows `entry.target` (`Shown`). When
  `entry.unrendered` is true (a format-2 target expression referenced an unfilled variable and stayed raw), the cell
  displays a warning `Badge` reading **unrendered target** (never colour alone) and a note below the table explains why.
- **Refusals.** Unknown or malformed presets from a typed address go to `previewTemplate`; the server's refusal
  (`422 library-error` or `400 bad-request`) shows in `ErrorBox` (`role="alert"`).

## Tests
`web/tests/presets-screens.test.ts` covers `TemplatePresets` (format-2 `agent` and preset-free `rust`),
`PresetSelector` (selecting, combining in order, clearing, focus restoration, rendered vs `unrendered target` markers),
route round-tripping and server refusals.
