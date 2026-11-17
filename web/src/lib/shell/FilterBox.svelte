<script lang="ts">
// The filter box of Library and Projects (REQ-002 §2.3): the list below it narrows as the user types; Esc clears it.
// Its field is the one the filter shortcut focuses (`../shortcuts-focus.ts`). Children (the Library's sort) sit
// beside the field and wrap under it in a narrow window.
import { onMount, type Snippet } from "svelte";
import { keepFilterField } from "../shortcuts-focus";

let { value = $bindable(""), label, children }: { value: string; label: string; children?: Snippet } = $props();

let field: HTMLInputElement | undefined = $state();

onMount(() => (field === undefined ? undefined : keepFilterField(field)));

function clearOnEscape(event: KeyboardEvent) {
  if (event.key === "Escape" && value !== "") {
    event.preventDefault();
    value = "";
  }
}
</script>

<div class="filter" role="search">
  <label>
    <span>{label}</span>
    <input
      bind:this={field}
      bind:value
      type="search"
      placeholder="part of a name"
      autocomplete="off"
      spellcheck="false"
      aria-keyshortcuts="f"
      onkeydown={clearOnEscape}
    >
  </label>
  {@render children?.()}
</div>

<style>
.filter {
  margin: var(--space-3) 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2) var(--space-4);
}
/* The label is as wide as its words and a 24rem field, not the row: growing, it pushed the controls after it to the
   far right of a wide window (DEF-006). In a narrow window it shrinks and the controls wrap under it. */
label {
  flex: 0 1 auto;
  min-width: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  font-size: var(--text-sm);
  font-weight: 600;
}
input {
  flex: 1;
  width: 24rem;
  min-width: 0;
  max-width: 24rem;
  font-weight: normal;
}
</style>
