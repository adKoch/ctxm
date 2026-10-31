<script lang="ts">
// Local edits, read-only: from what ctxm wrote to what is on disk, per changed file, as `ctxm diff` prints them
// (getLocalDiff), each file a card with its state's badge. A denylisted file says its content is withheld.
import type { Label } from "../lib/api/types";
import DiffLines from "../lib/DiffLines.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import StatusBadge from "../lib/ui/StatusBadge.svelte";
import WithheldNote from "../lib/WithheldNote.svelte";

let { context, project }: { context: ScreenContext; project: Label } = $props();

const diff = $derived(context.api.getLocalDiff(project.raw));
</script>

<section aria-labelledby="local-diff-title">
  <PageHeader id="local-diff-title">
    {#snippet title()}
      Local diff of <Shown label={project} />
    {/snippet}
    {#snippet subtitle()}
      What changed on disk since ctxm wrote each file.
    {/snippet}
  </PageHeader>
  {#await diff}
    <p>Loading the diff…</p>
  {:then found}
    {#if found.files.length === 0 && found.unreadable.length === 0}
      <p>No managed file was edited since ctxm wrote it.</p>
    {/if}
    {#each found.files as file (file.path.raw)}
      <div class="file-diff">
        <Card>
          {#snippet header()}
            <h3><Shown label={file.path} /></h3>
            <StatusBadge state={file.state} />
          {/snippet}
          {#if file.withheld}
            <WithheldNote />
          {:else}
            <DiffLines lines={file.lines} label={`local diff of ${file.path.shown}`} />
          {/if}
        </Card>
      </div>
    {/each}
    {#if found.unreadable.length > 0}
      <Card>
        {#snippet header()}
          <h3>Not readable</h3>
        {/snippet}
        <ul class="unreadable">
          {#each found.unreadable as file (file.path.raw)}
            <li><Shown label={file.path} />: <span class="problem">{file.reason}</span></li>
          {/each}
        </ul>
      </Card>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
h3 {
  margin: 0;
  font-size: var(--text-base);
  min-width: 0;
}
/* A long path wraps anywhere, every space kept, instead of widening the page (the h2 is PageHeader's). */
section :global(h2 .shown),
h3 :global(.shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
