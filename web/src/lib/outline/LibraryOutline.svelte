<script lang="ts">
// The whole library as an indented outline (REQ-008 §2a.1–2a.3): bases at the top, each template under what it links
// or was forked from, children in the sort choice's order. Folding starts unfolded and is not remembered; the filter
// keeps the matching templates with their paths from their bases. The lines: `OutlineBranch.svelte`.
import type { Label, TemplateSummary } from "../api/types";
import type { SortOrder } from "../sorting/inherited";
import { filteredOutline } from "./filtered";
import { Folding } from "./folding.svelte";
import { libraryOutline } from "./model";
import OutlineBranch from "./OutlineBranch.svelte";

let {
  templates,
  order,
  filter,
  open,
}: { templates: readonly TemplateSummary[]; order: SortOrder; filter: string; open: (name: Label) => void } = $props();

const roots = $derived(filteredOutline(libraryOutline(templates, order), filter));
const id = $props.id();
// Reads `open` on each click, so a new one from the screen is used.
const folding = new Folding(id, (name) => open(name));
</script>

<div class="outline" role="group" aria-label="library outline">
  {#if roots.length === 0}
    <p class="muted">No template matches.</p>
  {:else}
    <OutlineBranch nodes={roots} {folding} />
  {/if}
</div>
