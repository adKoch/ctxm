<script lang="ts">
// Structured preset names of an applied or drafted template instance, shown as text badges beside its canonical label.
import type { Label } from "../api/types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";

let { presets }: { presets: Label[] } = $props();
</script>

{#if presets.length > 0}
  <span class="presets">
    <span class="muted">{presets.length === 1 ? "preset:" : "presets:"}</span>
    {#each presets as preset (preset.raw)}
      <Badge><Shown label={preset} wrap="anywhere" /></Badge>
    {/each}
  </span>
{/if}

<style>
.presets {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
  margin-left: var(--space-1);
}
</style>
