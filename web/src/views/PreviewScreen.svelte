<script lang="ts">
// The flattened template: every link resolved, entries in apply order, the merged variable defaults
// (previewTemplate; the CLI's `ctxm show`).
import type { Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";

let { context, name }: { context: ScreenContext; name: Label } = $props();

const flattened = $derived(context.api.previewTemplate(name.raw));
</script>

<section aria-labelledby="preview-title">
  <h2 id="preview-title">Preview of <Shown label={name} /></h2>
  {#await flattened}
    <p>Flattening…</p>
  {:then found}
    <p class="muted">Library commit <code>{found.commit.slice(0, 12)}</code>; entries in the order they apply.</p>
    {#if found.entries.length === 0}
      <p>Nothing to apply.</p>
    {:else}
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
                <button
                  type="button"
                  class="link"
                  onclick={() => context.open({ kind: "fragment", path: entry.fragment })}
                >
                  <Shown label={entry.fragment} />
                </button>
              </td>
              <td>{entry.mergeType}</td>
              <td>{entry.rendered ? "rendered" : "plain"}</td>
              <td><Shown label={entry.source} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if found.variables.length > 0}
      <h3>Variables (merged defaults)</h3>
      <dl class="variables">
        {#each found.variables as variable (variable.name.raw)}
          <dt><Shown label={variable.name} /></dt>
          <dd><Shown label={variable.value} /></dd>
        {/each}
      </dl>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
