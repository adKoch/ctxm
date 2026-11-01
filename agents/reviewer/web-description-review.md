# Reviewing a web screen that saves into the library (TSK-074)
- A save moves the library tip; the next save must send the commit the last save answered as `readAt`, or it is
  refused as stale. Check where that commit is kept: screens are remounted per navigation (`{#key shown}` in
  `App.svelte`), so a plain `let` in the screen is enough.
- Library text in the list goes through `Shown` (the server's `shown`); rendered text through `MarkdownView`
  (sanitize.ts rebuilds allowed nodes). Grep for `{@html` in the diff; there should be none.
- `MarkdownView` maps `#` to `h3`: inside a card with an `h3` header, description headings sit at the card's level.
