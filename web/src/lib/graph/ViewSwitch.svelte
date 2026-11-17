<script module lang="ts">
export type LibraryView = "list" | "graph";
</script>

<script lang="ts">
// The Library's switch between its list of cards and the graph (REQ-007 §2.4). Not remembered (out of scope): every
// visit starts on the list.
import Button from "../ui/Button.svelte";

let { value = $bindable("list") }: { value: LibraryView } = $props();

const VIEWS = [
  { view: "list", word: "List" },
  { view: "graph", word: "Graph" },
] as const;
</script>

<div class="switch" role="group" aria-label="Show the templates as">
  {#each VIEWS as { view, word } (view)}
    <Button
      variant={value === view ? "primary" : "secondary"}
      aria-pressed={value === view}
      onclick={() => (value = view)}
      >{word}</Button
    >
  {/each}
</div>

<style>
.switch {
  display: flex;
  gap: var(--space-2);
}
</style>
