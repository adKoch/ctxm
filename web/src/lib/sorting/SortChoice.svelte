<script lang="ts">
// The sort of a template list (REQ-007): a labelled native `select`, so the keyboard uses it as any field and the
// shortcuts leave it alone (`../shortcuts.ts`). Not remembered: every visit starts at the default, `DEFAULT_SORT`.
import { DEFAULT_SORT, SORT_ORDERS, type SortOrder } from "./inherited";

let { value = $bindable(DEFAULT_SORT), label }: { value: SortOrder; label: string } = $props();

// Read from the field's `value`, not by `bind:value`: Svelte's binding finds the `:checked` option, which happy-dom
// (the component tests) does not match, so a test could never pick a sort.
function pick(event: Event & { currentTarget: HTMLSelectElement }) {
  value = SORT_ORDERS.find((choice) => choice.order === event.currentTarget.value)?.order ?? DEFAULT_SORT;
}
</script>

<label class="sort">
  <span>{label}</span>
  <select {value} onchange={pick}>
    {#each SORT_ORDERS as choice (choice.order)}
      <option value={choice.order}>{choice.label}</option>
    {/each}
  </select>
</label>

<style>
.sort {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  font-size: var(--text-sm);
  font-weight: 600;
}
select {
  min-width: 0;
  max-width: 100%;
  font-weight: normal;
}
</style>
