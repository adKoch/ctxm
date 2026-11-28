<script lang="ts">
// A plan's clash warning (`clashes` of getIncoming and getDraftPreview; REQ-010 d), as `ctxm status` words it: per
// template and pair of pins, the entries both write and the newer release that removes the clash. Clashes the plan
// could not read are said in words, never shown as "nothing clashes"; none to show says nothing. The incoming update
// and the draft both show it.
import type { PlanClashes } from "../api/clash-types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Card from "../ui/Card.svelte";
import { pinWords } from "./clash-words";

let { clashes }: { clashes: PlanClashes } = $props();
</script>

{#if clashes.state === "unread"}
  <p class="clashes-unread" role="status">
    <Badge tone="warning">clashes not read</Badge>
    The library could not be read to check whether two versions of a template write the same entries. This does not mean
    nothing clashes.
  </p>
{:else if clashes.groups.length > 0}
  <Card label="clash warning">
    {#snippet header()}
      <Badge tone="warning">warning: clash</Badge>
      Two versions of a template write the same entries
    {/snippet}
    <ul class="clash-groups">
      {#each clashes.groups as group, index (index)}
        <li class="clash-group">
          <p>
            <Shown label={group.template} wrap="anywhere" />: {pinWords(group.replaced)} is replaced by
            {pinWords(group.used)}, which is linked later; these entries come from the later one:
          </p>
          <ul class="clash-entries">
            {#each group.entries as entry, entryIndex (entryIndex)}
              <li>
                <Shown label={entry.fragment} wrap="anywhere" />
                →
                <Shown label={entry.target} wrap="anywhere" />
              </li>
            {/each}
          </ul>
          <p class="clash-remedy">
            {#if group.removedBy === null}
              No newer release removes this clash.
            {:else}
              Moving to <Shown label={group.removedBy.release} wrap="anywhere" /> removes it; that release links
              <Shown label={group.removedBy.links} wrap="anywhere" />.
            {/if}
          </p>
        </li>
      {/each}
    </ul>
  </Card>
{/if}

<style>
.clashes-unread {
  border-left: 4px solid var(--color-warning-border);
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
.clash-groups {
  margin: 0;
  padding: 0;
  list-style: none;
}
.clash-group + .clash-group {
  margin-top: var(--space-3);
  padding-top: var(--space-3);
  border-top: 1px solid var(--color-border);
}
.clash-group p {
  margin: 0 0 var(--space-1);
}
.clash-entries {
  margin: 0 0 var(--space-1);
  padding-left: var(--space-5);
}
</style>
