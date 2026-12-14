<script lang="ts">
// Keyboard-accessible preset selector for the Preview screen: lets the user toggle and combine presets in selection
// order, see the applied order, and clear them.
import { onMount } from "svelte";
import type { Label, PresetSummary } from "../api/types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";
import { typedText } from "../visible";
import { FIRST_PRESET } from "./preset-focus";

interface Props {
  available: PresetSummary[];
  /** Raw preset names currently applied, in order. */
  selected: string[];
  choose: (presets: string[], focusTarget: string) => void;
  /** Raw preset name (or `FIRST_PRESET`) to restore focus to on mount, or `null`. */
  focusedTarget: string | null;
}

let { available, selected, choose, focusedTarget }: Props = $props();

let container: HTMLElement | undefined = $state();

onMount(() => {
  if (focusedTarget === null || hasFocusedControl()) {
    return;
  }
  const inputs = [...(container?.querySelectorAll<HTMLInputElement>('input[type="checkbox"]') ?? [])];
  const match =
    focusedTarget === FIRST_PRESET ? inputs[0] : inputs.find((input) => input.dataset.preset === focusedTarget);
  match?.focus();
});

function hasFocusedControl(): boolean {
  const active = document.activeElement;
  return active !== null && active !== document.body && active.isConnected;
}

function toggle(preset: string) {
  const next = selected.includes(preset) ? selected.filter((name) => name !== preset) : [...selected, preset];
  choose(next, preset);
}

function clear() {
  choose([], FIRST_PRESET);
}

function labelOf(raw: string): Label | undefined {
  return available.find((preset) => preset.name.raw === raw)?.name;
}
</script>

{#if available.length > 0}
  <Card>
    {#snippet header()}
      <h3>Presets</h3>
    {/snippet}
    <fieldset class="preset-group" bind:this={container}>
      <legend class="muted">Select presets to apply in order</legend>
      <div class="preset-options">
        {#each available as preset (preset.name.raw)}
          <label class="preset-option">
            <input
              type="checkbox"
              checked={selected.includes(preset.name.raw)}
              data-preset={preset.name.raw}
              onchange={() => toggle(preset.name.raw)}
            >
            <span class="preset-name"><Shown label={preset.name} wrap="anywhere" /></span>
            <Badge tone={preset.source === "template" ? "accent" : "info"}>{preset.source}</Badge>
            {#if preset.description !== null}
              <span class="muted preset-description"><Shown label={preset.description} wrap="words" /></span>
            {/if}
          </label>
        {/each}
      </div>
    </fieldset>
    {#if selected.length > 0}
      <div class="applied-order">
        <span class="muted">Applied order:</span>
        <span class="order-list">
          {#each selected as raw, index (`${index}:${raw}`)}
            {@const found = labelOf(raw)}
            {index > 0 ? ", " : ""}
            {#if found}
              <Shown label={found} wrap="anywhere" />
            {:else}
              {typedText(raw)}
            {/if}
          {/each}
        </span>
        <Button onclick={clear}>Clear presets</Button>
      </div>
    {/if}
  </Card>
{/if}

<style>
h3 {
  margin: 0;
}
.preset-group {
  border: none;
  margin: 0;
  padding: 0;
}
.preset-group legend {
  font-size: var(--text-sm);
  margin-bottom: var(--space-2);
  padding: 0;
}
.preset-options {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}
.preset-option {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
  cursor: pointer;
}
.preset-name {
  font-weight: 600;
}
.preset-description {
  font-size: var(--text-sm);
}
.applied-order {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin-top: var(--space-3);
  padding-top: var(--space-2);
  border-top: 1px solid var(--color-border);
}
.order-list {
  font-weight: 600;
}
</style>
