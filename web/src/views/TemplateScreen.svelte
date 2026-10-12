<script lang="ts">
// One template as its template.toml writes it, links not expanded (getTemplate).
import type { Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";

let { context, name }: { context: ScreenContext; name: Label } = $props();

const template = $derived(context.api.getTemplate(name.raw));
</script>

<section aria-labelledby="template-title">
  <h2 id="template-title">Template <Shown label={name} /></h2>
  {#await template}
    <p>Loading the template…</p>
  {:then found}
    {#if found.description}
      <p><Shown label={found.description} /></p>
    {/if}
    <p>
      <button type="button" onclick={() => context.open({ kind: "preview", name: found.name })}>
        Preview flattened
      </button>
    </p>
    {#if found.forkedFrom.length > 0}
      <h3>Copied from</h3>
      <ul>
        {#each found.forkedFrom as source (source.raw)}
          <li><Shown label={source} /></li>
        {/each}
      </ul>
    {/if}

    <h3>Entries</h3>
    {#if found.items.length === 0}
      <p>No entries.</p>
    {:else}
      <ol class="items">
        {#each found.items as item, index (index)}
          <li>
            {#if item.kind === "link"}
              <span class="tag">link</span>
              <button
                type="button"
                class="link"
                onclick={() => context.open({ kind: "template", name: item.template })}
              >
                <Shown label={item.template} />
              </button>
            {:else}
              <span class="tag">fragment</span>
              <button
                type="button"
                class="link"
                onclick={() => context.open({ kind: "fragment", path: item.fragment })}
              >
                <Shown label={item.fragment} />
              </button>
              → <Shown label={item.target} />
              <span class="muted">{item.mergeType ?? "default"}{item.render ? ", rendered" : ""}</span>
            {/if}
          </li>
        {/each}
      </ol>
    {/if}

    {#if found.variables.length > 0}
      <h3>Variables</h3>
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
