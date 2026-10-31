<script lang="ts">
// A screen's header: its title (the screen's one h2; `id` for an `aria-labelledby`), an optional line under it, and
// the screen's actions, which wrap under the title in a narrow window.
import type { Snippet } from "svelte";

let { id, title, subtitle, actions }: { id?: string; title: Snippet; subtitle?: Snippet; actions?: Snippet } = $props();
</script>

<header class="page-header">
  <div class="titles">
    <h2 {id}>{@render title()}</h2>
    {#if subtitle}
      <p class="subtitle">{@render subtitle()}</p>
    {/if}
  </div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</header>

<style>
.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  justify-content: space-between;
  gap: var(--space-3) var(--space-4);
  padding-bottom: var(--space-3);
  margin: var(--space-5) 0 var(--space-4);
  border-bottom: 1px solid var(--color-border);
}
.titles {
  min-width: 0;
}
/* Every screen's long title wraps here, a name in it included (every space kept), instead of widening the page. */
h2 {
  margin: 0;
  overflow-wrap: anywhere;
}
h2 :global(.shown) {
  white-space: pre-wrap;
}
.subtitle {
  margin: var(--space-1) 0 0;
  color: var(--color-text-muted);
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}
</style>
