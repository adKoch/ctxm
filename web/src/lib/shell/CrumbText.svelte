<script lang="ts">
// A breadcrumb part's text: a name in the server's shown form as text, every space kept, wrapping anywhere so a long
// one stays in the window; a fixed word as it is.
import type { Crumb } from "./trail";

let { crumb }: { crumb: Crumb } = $props();
</script>

{#if crumb.name}
  <span class="shown">{crumb.text}</span>
{:else}
  {crumb.text}
{/if}

<style>
.shown {
  white-space: pre-wrap;
  font-family: var(--font-mono);
}
</style>
