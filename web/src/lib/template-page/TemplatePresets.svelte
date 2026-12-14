<script lang="ts">
// Available presets of a template (REQ-014, contract 0.8.0): name, source (library or template), optional description
// and preset variables, shown read-only on the template page.
import type { PresetSummary } from "../api/types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Card from "../ui/Card.svelte";

let { presets }: { presets: PresetSummary[] } = $props();
</script>

{#if presets.length > 0}
  <Card>
    {#snippet header()}
      <h3>Presets</h3>
    {/snippet}
    <ul class="presets">
      {#each presets as preset (preset.name.raw)}
        <li class="preset">
          <div class="preset-head">
            <span class="preset-name"><Shown label={preset.name} wrap="anywhere" /></span>
            <Badge tone={preset.source === "template" ? "accent" : "info"}>{preset.source}</Badge>
          </div>
          {#if preset.description !== null}
            <p class="preset-description muted"><Shown label={preset.description} wrap="words" /></p>
          {/if}
          {#if preset.variables.length > 0}
            <dl class="variables preset-variables">
              {#each preset.variables as variable (variable.name.raw)}
                <dt><Shown label={variable.name} wrap="anywhere" /></dt>
                <dd><Shown label={variable.value} wrap="anywhere" /></dd>
              {/each}
            </dl>
          {/if}
        </li>
      {/each}
    </ul>
  </Card>
{/if}

<style>
h3 {
  margin: 0;
}
.presets {
  list-style: none;
  margin: 0;
  padding: 0;
}
.preset {
  padding: var(--space-2) 0;
  border-bottom: 1px solid var(--color-border);
}
.preset:last-child {
  border-bottom: none;
  padding-bottom: 0;
}
.preset:first-child {
  padding-top: 0;
}
.preset-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
}
.preset-name {
  font-weight: 600;
}
.preset-description {
  margin: var(--space-1) 0 0;
}
.preset-variables {
  margin: var(--space-2) 0 0;
}
</style>
