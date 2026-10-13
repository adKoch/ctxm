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
  font-family: ui-monospace, monospace;
  border: 1px solid #ccc;
  overflow-x: auto;
  margin: 0.5rem 0;
}
.line {
  white-space: pre;
  min-height: 1.4em;
  padding: 0 0.5rem;
}
.file {
  font-weight: bold;
}
.hunk {
  color: #5b3cc4;
}
.added {
  background: #e6ffec;
}
.removed {
  background: #ffebe9;
}
</style>
