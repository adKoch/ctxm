<script lang="ts">
// What writes a file, in words: its templates in order (each name as the server shows it), then "the project's own"
// when the own layer writes it too, separated by commas as `ctxm status` lists them.
import type { Label } from "../api/types";
import Shown from "../Shown.svelte";
import { writersOf } from "./words";

let { templates, own }: { templates: Label[]; own: boolean } = $props();

const writers = $derived(writersOf(templates, own));
</script>

<span class="written-by">
  {#each writers as writer, index (index)}
    {#if writer.kind === "template"}
      {index > 0 ? ", " : ""}<Shown label={writer.name} />
    {:else}
      {index > 0 ? ", " : ""}<span class="words">{writer.words}</span>
    {/if}
  {/each}
</span>

<style>
.words {
  font-style: italic;
}
</style>
