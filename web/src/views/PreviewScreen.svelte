<script lang="ts">
// The flattened template: every link resolved, entries in apply order, the merged variable defaults
// (previewTemplate; the CLI's `ctxm show`).
import type { Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

let { context, name }: { context: ScreenContext; name: Label } = $props();

const flattened = $derived(context.api.previewTemplate(name.raw));
// For the header, which says nothing on a failure: the screen's body shows the error.
const flattenedOrNothing = $derived(flattened.catch(() => null));
</script>

<section aria-labelledby="preview-title">
  <PageHeader id="preview-title">
    {#snippet title()}
      Preview of <Shown label={name} />
    {/snippet}
    {#snippet subtitle()}
      {#await flattenedOrNothing then found}
        {#if found}
          Library commit <code>{found.commit.slice(0, 12)}</code>; entries in the order they apply.
        {/if}
      {/await}
    {/snippet}
  </PageHeader>
  {#await flattened}
    <p>Flattening…</p>
  {:then found}
    <Card>
      {#snippet header()}
        <h3>Entries</h3>
      {/snippet}
      {#if found.entries.length === 0}
        <p>Nothing to apply.</p>
      {:else}
        <div class="scroll">
          <table class="entries">
            <thead>
              <tr>
                <th>#</th>
                <th>Target</th>
                <th>Fragment</th>
                <th>Merge type</th>
                <th>Variables</th>
                <th>From</th>
              </tr>
            </thead>
            <tbody>
              {#each found.entries as entry, index (index)}
                <tr>
                  <td>{index + 1}</td>
                  <td><Shown label={entry.target} /></td>
                  <td>
                    <Button variant="link" onclick={() => context.open({ kind: "fragment", path: entry.fragment })}>
                      <Shown label={entry.fragment} />
                    </Button>
                  </td>
                  <td><Badge>{entry.mergeType}</Badge></td>
                  <td>
                    {#if entry.rendered}
                      <Badge tone="warning">rendered</Badge>
                    {:else}
                      <span class="muted">plain</span>
                    {/if}
                  </td>
                  <td><Shown label={entry.source} /></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </Card>
    {#if found.variables.length > 0}
      <Card>
        {#snippet header()}
          <h3>Variables (merged defaults)</h3>
        {/snippet}
        <dl class="variables">
          {#each found.variables as variable (variable.name.raw)}
            <dt><Shown label={variable.name} /></dt>
            <dd><Shown label={variable.value} /></dd>
          {/each}
        </dl>
      </Card>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
h3 {
  margin: 0;
}
/* A long name wraps rather than widening the screen; every space is still kept. */
section :global(.shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
/* The table keeps its columns readable and scrolls inside its card in a narrow window. */
.scroll {
  overflow-x: auto;
}
.entries {
  width: 100%;
  overflow-wrap: normal;
}
.entries :global(.shown) {
  white-space: pre;
}
.entries th {
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  white-space: nowrap;
}
</style>
