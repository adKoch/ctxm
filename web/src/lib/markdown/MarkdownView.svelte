<script lang="ts">
// Markdown shown rendered, read-only (ADR-018 §1): a whole file's preview, or a description. The nodes come from
// `render.ts` through `sanitize.ts`, never as HTML set on the page, so the page's CSP and the hostile-text rules hold.
// Its headings start at the level the screen set (`headings.ts`).
import { markdownHeading } from "./headings";
import { renderMarkdown } from "./render";
import { sanitize } from "./sanitize";

let { text, label }: { text: string; label: string } = $props();

let host: HTMLElement;
const top = markdownHeading();

$effect(() => {
  host.replaceChildren(sanitize(renderMarkdown(text), host.ownerDocument, top));
});
</script>

<article class="markdown" aria-label={label} bind:this={host}></article>

<style>
.markdown {
  overflow-wrap: anywhere;
  min-width: 0;
}
/* Prose stops at about 80 characters a line, at the page's left content edge (REQ-003 §2.7). `ch` is the width of
   a "0", wider than Geist's average letter: 55ch holds about 80 (measured in Chrome). Being each element's own font,
   a heading holds about as many of its larger letters. Tables and code blocks keep the full width. */
.markdown :global(:is(p, ul, ol, blockquote, .md-h1, .md-h2, .md-h3, .md-h4, .md-h5, .md-h6)) {
  max-width: 55ch;
}
.markdown > :global(:first-child) {
  margin-top: 0;
}
.markdown :global(.md-h1) {
  font-size: var(--text-xl);
}
.markdown :global(.md-h2) {
  font-size: var(--text-lg);
}
.markdown :global(:is(.md-h3, .md-h4, .md-h5, .md-h6)) {
  font-size: var(--text-base);
}
.markdown :global(blockquote) {
  margin: var(--space-3) 0;
  padding-left: var(--space-3);
  border-left: 4px solid var(--color-border);
  color: var(--color-text-muted);
}
.markdown :global(pre) {
  white-space: pre-wrap;
}
/* A wide table scrolls inside itself, so the page never scrolls sideways (REQ-002 §3, 400 px). */
.markdown :global(table) {
  display: block;
  max-width: 100%;
  overflow-x: auto;
  border-collapse: collapse;
  overflow-wrap: normal;
}
.markdown :global(:is(th, td)) {
  border: 1px solid var(--color-border);
  padding: var(--space-1) var(--space-2);
  text-align: left;
}
.markdown :global(.md-align-center) {
  text-align: center;
}
.markdown :global(.md-align-right) {
  text-align: right;
}
.markdown :global(.md-hidden) {
  font-family: var(--font-mono);
  color: var(--color-hidden-char);
}
.markdown :global(.md-image) {
  font-style: italic;
  color: var(--color-text-muted);
}
.markdown :global(hr) {
  border: 0;
  border-top: 1px solid var(--color-border);
}
</style>
