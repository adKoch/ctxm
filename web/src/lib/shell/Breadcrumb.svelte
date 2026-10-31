<script lang="ts">
// The breadcrumb: the way to the screen shown, each part a link to its screen, the last one the screen itself
// (`aria-current="page"`). The separators are decoration, hidden from screen readers.
import type { Screen } from "../navigation";
import CrumbText from "./CrumbText.svelte";
import ScreenLink from "./ScreenLink.svelte";
import type { Crumb } from "./trail";

let { trail, open }: { trail: Crumb[]; open: (screen: Screen) => void } = $props();
</script>

<nav aria-label="Breadcrumb" class="breadcrumb">
  <ol>
    {#each trail as crumb, index (index)}
      {@const last = index === trail.length - 1}
      <li>
        {#if crumb.screen}
          <ScreenLink screen={crumb.screen} {open} current={last} title={crumb.title}><CrumbText {crumb} /></ScreenLink>
        {:else}
          <span aria-current={last ? "page" : undefined}><CrumbText {crumb} /></span>
        {/if}
      </li>
    {/each}
  </ol>
</nav>

<style>
.breadcrumb {
  min-width: 0;
}
ol {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: var(--space-1) 0;
  list-style: none;
  margin: 0;
  padding: 0;
  font-size: var(--text-sm);
}
li {
  min-width: 0;
  overflow-wrap: anywhere;
}
li + li::before {
  content: "›" / "";
  padding: 0 var(--space-2);
  color: var(--color-text-muted);
}
li :global([aria-current="page"]) {
  color: var(--color-text);
  font-weight: 600;
  text-decoration: none;
}
</style>
