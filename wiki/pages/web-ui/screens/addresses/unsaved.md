---
covers: [web/src/lib/unsaved/**, web/src/App.svelte, web/src/lib/navigation.ts]
reviewed: 2026-11-09
---
# Unsaved changes (TSK-087, REQ-004 §2.4)

How the UI asks before it drops text that was not saved: the hold, the question, the keys and the browser's own leave
question. The addresses themselves: `README.md`.

- `lib/unsaved/unsaved.ts`: a part with text not saved calls `holdUnsaved(isUnsaved)` while it is set up (Compose,
  `EditableDescription`, `TemplateForm`: a draft whose `sentTextOf` differs from the one read). `hasUnsaved` asks
  every mounted one.
- `lib/unsaved/leave-guard.svelte.ts` (`LeaveGuard`) and `LeaveQuestion.svelte`: App's `open` (sidebar, breadcrumb,
  shortcuts, a screen's buttons) waits for the answer; `replace` never asks, as a screen replaces itself only after
  its save. A modal `<dialog>`, *Stay* focused, Esc stays; the focus goes back where it was.
- Only the question reacts to keys (TSK-098): a modal leaves window listeners live, so `LeaveQuestion`'s capturing
  window `keydown` `stopPropagation`s every key (shortcuts and screens never see it); Esc stays, Tab and Enter keep
  their default (Chrome-checked).
- `open(screen, then?)`: `then` runs once the screen is shown, so after *Leave*, never after *Stay* (`f`,
  `../shortcuts/keys.md`). Screens get the one-argument form.
- Back or Forward has moved the address already, and the page cannot tell which: *Stay* pushes the screen's entry
  again (`entryFor`, same shape), so entries after it are dropped, as by any new screen.
- A reload or closing the tab: `beforeunload` is `preventDefault`ed (and `returnValue` set) only while
  `hasUnsaved()`; the browser words that question.
