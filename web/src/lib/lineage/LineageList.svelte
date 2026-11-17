<script lang="ts">
// What a template inherits from, one line per ancestor in the answer's order: a forked source's "forked" pill (a direct
// or indirect one has none: its section's title says the kind), the name, and for an indirect link the template it comes through, for a forked source the commit it was copied at.
// With `open`, a name the library holds opens that template; a missing one stays plain text and says so.
import type { Ancestor, Label } from "../api/types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";
import { KIND_PILLS } from "./kinds";

let { ancestors, open }: { ancestors: Ancestor[]; open?: (name: Label) => void } = $props();
</script>

<ul class="lineage">
  {#each ancestors as ancestor, index (index)}
    {@const pill = KIND_PILLS[ancestor.kind]}
    <li class={`ancestor-${ancestor.kind}`}>
      {#if pill !== undefined}
        <Badge tone={pill.tone}>{pill.word}</Badge>
      {/if}
      {#if open !== undefined && ancestor.inLibrary}
        <Button variant="link" onclick={() => open(ancestor.template)}>
          <Shown label={ancestor.template} wrap="anywhere" />
        </Button>
      {:else}
        <span class="name"><Shown label={ancestor.template} wrap="anywhere" /></span>
      {/if}
      {#if ancestor.kind === "indirect"}
        <span class="muted">via <Shown label={ancestor.via} wrap="anywhere" /></span>
      {:else if ancestor.kind === "forked" && ancestor.commit !== null}
        <span class="muted">at <Shown label={ancestor.commit} wrap="anywhere" /></span>
      {/if}
      {#if !ancestor.inLibrary}
        <span class="muted">(not in the library)</span>
      {/if}
    </li>
  {/each}
</ul>

<style>
.lineage {
  list-style: none;
  padding: 0;
  margin: 0;
}
.lineage li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
  padding: var(--space-1) 0;
  min-width: 0;
}
.name,
.muted {
  min-width: 0;
}
</style>
