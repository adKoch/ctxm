# Reviewing a web UI restyle (TSK-058)

- A restyle that is "behaviour unchanged" is quickest to check per screen: compare the API calls in the script
  block (`context.api.*`), the `context.open` targets, and the button texts and aria-labels before and after; the
  markup around them can change freely.
- A second `{#await}` on the same promise (header and body) needs `promise.catch(() => null)`: an await without a
  catch is an unhandled rejection in Vitest, an empty `{:catch}` fails lint. Expect this pattern, not a bug.
- `Card` is a `<section>` with `aria-label`; tests find a card by that label.
- Screens restyled in a wave copy the same per-screen CSS when `app.css` is outside their scope: file one proposed
  correction rather than a finding per task.
