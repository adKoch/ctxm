<script lang="ts">
// What a review says about one file besides its change, as the CLI's review does: `EXECUTABLE`, `CONFLICT`, every
// code-running mark (ADR-008, prominently), its warnings and a withheld content. The incoming update and the draft
// both show it; `children` adds a note of their own (the draft's "no longer managed").
import type { Snippet } from "svelte";
import type { ReviewedFile } from "../api/types";
import CodeMarks from "../CodeMarks.svelte";
import Badge from "../ui/Badge.svelte";

let { file, children }: { file: ReviewedFile; children?: Snippet } = $props();
</script>

<span class="review-notes">
  {#if file.executable}
    <strong class="mark">EXECUTABLE</strong>
  {/if}
  {#if file.conflicted}
    <span class="conflict"><Badge tone="danger">CONFLICT</Badge></span>
  {/if}
  <CodeMarks marks={file.marks} />
  {#each file.warnings as warning (warning)}
    <span class="warning"><Badge tone="warning">warning: {warning}</Badge></span>
  {/each}
  {#if file.withheld}
    <span class="withheld-tag"><Badge tone="neutral">content withheld</Badge></span>
  {/if}
  {@render children?.()}
</span>

<style>
.review-notes {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
}
</style>
