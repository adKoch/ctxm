<script lang="ts">
// What a template inherits from in two sections that open and close (REQ-006 amendment 1): "Inherits directly from"
// (direct links and forked-from sources), open at first, and "Inherits indirectly from", closed at first. A section
// with nothing to list is not shown. Each instance keeps its own state, and nothing is remembered across reloads.
import type { Ancestor, Label } from "../api/types";
import LineageList from "./LineageList.svelte";
import { sectionsOf } from "./sections";

let { ancestors, open, level }: { ancestors: Ancestor[]; open?: (name: Label) => void; level: 3 | 4 } = $props();

const sections = $derived(sectionsOf(ancestors));
// Which sections are open, by their key; the defaults until the user toggles one.
let shown = $state<Record<string, boolean>>({});
const id = $props.id();
</script>

{#each sections as section (section.key)}
  {@const expanded = shown[section.key] ?? section.openAtFirst}
  <section class="lineage-section" aria-label={section.title.toLowerCase()}>
    <svelte:element this={`h${level}`}>
      <button
        type="button"
        class="toggle"
        aria-expanded={expanded}
        aria-controls={`${id}-${section.key}`}
        onclick={() => {
          shown[section.key] = !expanded;
        }}
      >
        {section.title}
      </button>
    </svelte:element>
    <div id={`${id}-${section.key}`} hidden={!expanded}>
      {#if expanded}
        <LineageList ancestors={section.ancestors} {open} />
      {/if}
    </div>
  </section>
{/each}

<style>
.lineage-section + .lineage-section {
  margin-top: var(--space-1);
}
h3,
h4 {
  margin: 0;
  font-size: var(--text-sm);
}
.toggle {
  display: inline-flex;
  align-items: center;
  gap: var(--space-1);
  background: none;
  border: none;
  padding: var(--space-1) 0;
  min-height: 2rem;
  color: var(--color-text-muted);
  font: inherit;
  font-weight: 600;
  text-align: start;
  cursor: pointer;
}
.toggle:hover {
  color: var(--color-text);
}
/* The marker says open or closed beside aria-expanded; its alt text is empty, so it is not read out. */
.toggle::before {
  content: "\25B8" / "";
  display: inline-block;
  width: 1em;
}
.toggle[aria-expanded="true"]::before {
  content: "\25BE" / "";
}
</style>
