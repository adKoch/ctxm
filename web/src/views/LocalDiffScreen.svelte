<script lang="ts">
// Local edits, read-only: from what ctxm wrote to what is on disk, per changed file, as `ctxm diff` prints them
// (getLocalDiff). A denylisted file says its content is withheld.
import type { Label } from "../lib/api/types";
import DiffLines from "../lib/DiffLines.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import WithheldNote from "../lib/WithheldNote.svelte";

let { context, project }: { context: ScreenContext; project: Label } = $props();

const diff = $derived(context.api.getLocalDiff(project.raw));
</script>

<section aria-labelledby="local-diff-title">
  <h2 id="local-diff-title">Local diff of <Shown label={project} /></h2>
  {#await diff}
    <p>Loading the diff…</p>
  {:then found}
    {#if found.files.length === 0 && found.unreadable.length === 0}
      <p>No managed file was edited since ctxm wrote it.</p>
    {/if}
    {#each found.files as file (file.path.raw)}
      <article class="file-diff">
        <h3><Shown label={file.path} /> <span class="state">{file.state}</span></h3>
        {#if file.withheld}
          <WithheldNote />
        {:else}
          <DiffLines lines={file.lines} label={`local diff of ${file.path.shown}`} />
        {/if}
      </article>
    {/each}
    {#if found.unreadable.length > 0}
      <h3>Not readable</h3>
      <ul class="unreadable">
        {#each found.unreadable as file (file.path.raw)}
          <li><Shown label={file.path} />: <span class="problem">{file.reason}</span></li>
        {/each}
      </ul>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
