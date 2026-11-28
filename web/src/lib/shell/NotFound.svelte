<script lang="ts">
// "Not found" (REQ-002 §2.1): what an address names that is not there, each name as the user typed it, and the way to
// a section's list.
import type { Screen } from "../navigation";
import type { Missing } from "../routes-lookup";
import Shown from "../Shown.svelte";

let { missing, open }: { missing: Missing; open: (screen: Screen) => void } = $props();
</script>

<section aria-labelledby="missing-title" class="missing">
  <h2 id="missing-title">Not found</h2>
  <p>
    {#if missing.kind === "missing-template"}
      The library has no template <Shown typed={missing.name} wrap="anywhere" />.
    {:else if missing.kind === "missing-fragment"}
      The library has no fragment <Shown typed={missing.path} wrap="anywhere" />.
    {:else if missing.kind === "missing-project" && missing.gone}
      The folder of the project <Shown typed={missing.project} wrap="anywhere" /> is gone from disk.
    {:else if missing.kind === "missing-project"}
      No project <Shown typed={missing.project} wrap="anywhere" /> is registered.
    {:else if missing.kind === "missing-file"}
      The project <Shown typed={missing.project} wrap="anywhere" /> has no managed file
      <Shown typed={missing.file} wrap="anywhere" />.
    {:else}
      This address names no screen of ctxm.
    {/if}
  </p>
  <p>
    <button type="button" onclick={() => open({ kind: "library" })}>Go to the Library</button>
    <button type="button" onclick={() => open({ kind: "projects" })}>Go to Projects</button>
  </p>
</section>
