<script lang="ts">
// A card: a bordered surface for one thing on a screen (a template, a project, a review). `header` is its top line
// (a title, badges, actions); `label` names it for assistive technology when it is a region of its own.
import type { Snippet } from "svelte";

let { header, label, children }: { header?: Snippet; label?: string; children: Snippet } = $props();
</script>

<section class="card" aria-label={label}>
  {#if header}
    <div class="card-header">{@render header()}</div>
  {/if}
  <div class="card-body">{@render children()}</div>
</section>

<style>
.card {
  background: var(--color-surface);
  color: var(--color-text);
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  margin: var(--space-3) 0;
  min-width: 0;
}
.card-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-3) var(--space-4);
  border-bottom: 1px solid var(--color-border);
  font-weight: 600;
}
.card-body {
  padding: var(--space-3) var(--space-4);
  overflow-wrap: anywhere;
}
.card-body > :global(:first-child) {
  margin-top: 0;
}
.card-body > :global(:last-child) {
  margin-bottom: 0;
}
</style>
