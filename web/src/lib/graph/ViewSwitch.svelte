<script module lang="ts">
export type LibraryView = "list" | "outline" | "graph" | "network";

/** Whether the view shows the sort choice: the views that list templates in an order (REQ-008 §2a.2). */
export function viewSorts(view: LibraryView): boolean {
  return view === "list" || view === "outline";
}
</script>

<script lang="ts">
// The Library's switch between its list of cards, the outline, the layered graph and the network (REQ-007 §2.4,
// REQ-008 §2.2). Not remembered (out of scope): every visit starts on the list.
import Button from "../ui/Button.svelte";

let { value = $bindable("list") }: { value: LibraryView } = $props();

const VIEWS = [
  { view: "list", word: "List" },
  { view: "outline", word: "Outline" },
  { view: "graph", word: "Graph" },
  { view: "network", word: "Network" },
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
/* Four words: in a narrow window the buttons wrap onto a second line rather than push the page sideways. */
.switch {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}
</style>
