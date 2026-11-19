<script lang="ts">
// A previewed file's lines, each marked by where it comes from (REQ-009 §2.4): a template's name, "the project's own"
// or "already in the file", always as words in a badge (its tone a second sign, never the only one), as
// `ctxm draft show <file>` marks them. Line text is text, never HTML, hidden characters as `\u{X}`.
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import type { Tone } from "../ui/status";
import type { MarkedLine, Writer } from "./words";

let { lines, label }: { lines: MarkedLine[]; label: string } = $props();

const TONES: Record<Writer["kind"], Tone> = { template: "info", own: "accent", existing: "neutral" };
</script>

<div class="marked-lines" role="group" aria-label={label}>
  {#each lines as line (line.number)}
    <div class={["line", `from-${line.writer.kind}`]}>
      <span class="source">
        <Badge tone={TONES[line.writer.kind]}>
          {#if line.writer.kind === "template"}
            <Shown label={line.writer.name} wrap="anywhere" />
          {:else}
            {line.writer.words}
          {/if}
        </Badge>
      </span>
      <span class="number" aria-hidden="true">{line.number}</span>
      <code class="text">{line.text}</code>
    </div>
  {/each}
</div>

<style>
.marked-lines {
  display: grid;
  grid-template-columns: minmax(6rem, max-content) auto minmax(0, 1fr);
  font-size: var(--text-sm);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  overflow: hidden;
}
.line {
  display: contents;
}
.line > * {
  padding: var(--space-1) var(--space-2);
  border-bottom: 1px solid var(--color-border);
}
.source {
  max-width: 16rem;
}
.number {
  color: var(--color-text-muted);
  text-align: right;
  font-family: var(--font-mono);
}
.text {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  background: none;
}

/* At phone width each line's source sits above its text, so the text keeps the whole width. */
@media (max-width: 40rem) {
  .marked-lines {
    grid-template-columns: auto minmax(0, 1fr);
  }
  .source {
    grid-column: 1 / -1;
    max-width: none;
    border-bottom: none;
    padding-bottom: 0;
  }
}
</style>
