<script lang="ts">
// A unified diff as the contract returns it: `DiffLine`s are `ctxm diff`'s lines, already escaped, so they are shown
// as they are, as text (never HTML), one element per line.
import type { DiffLine } from "./api/types";

let { lines, label }: { lines: DiffLine[]; label: string } = $props();

function kind(line: DiffLine): string {
  if (line.startsWith("+++ ") || line.startsWith("--- ")) {
    return "file";
  }
  if (line.startsWith("@@")) {
    return "hunk";
  }
  if (line.startsWith("+")) {
    return "added";
  }
  if (line.startsWith("-")) {
    return "removed";
  }
  return "context";
}
</script>

<div class="diff" role="group" aria-label={label}>
  {#each lines as line, index (index)}
    <div class={`line ${kind(line)}`}>{line}</div>
  {/each}
</div>

<style>
.diff {
  font-family: var(--font-mono);
  font-size: var(--text-sm);
  background: var(--color-code-bg);
  color: var(--color-code-text);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-sm);
  overflow-x: auto;
  margin: var(--space-2) 0;
}
/* Each line has a bar on its left, coloured for an added or a removed line: the two differ by more than a tint and
 * their sign, in either theme (REQ-002 §2.2). */
.line {
  white-space: pre;
  min-height: 1.4em;
  padding: 0 var(--space-2);
  border-left: 4px solid transparent;
}
.file {
  font-weight: bold;
}
.hunk {
  color: var(--color-hunk);
}
.added {
  background: var(--color-diff-added-bg);
  border-left-color: var(--badge-success-text);
}
.removed {
  background: var(--color-diff-removed-bg);
  border-left-color: var(--badge-danger-text);
}
</style>
