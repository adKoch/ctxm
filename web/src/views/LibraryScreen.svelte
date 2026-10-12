<script lang="ts">
// Browse: where the library is and its templates (getLibrary, listTemplates).
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";

let { context }: { context: ScreenContext } = $props();

const library = $derived(context.api.getLibrary());
const templates = $derived(context.api.listTemplates());
</script>

<section aria-labelledby="library-title">
  <h2 id="library-title">Library</h2>
  {#await library}
    <p>Loading the library…</p>
  {:then found}
    <p class="library">
      <Shown label={found.path} />
      <span class="muted">({found.origin}, commit <code>{found.commit.slice(0, 12)}</code>)</span>
    </p>
  {:catch error}
    <ErrorBox {error} />
  {/await}

  <h3>Templates</h3>
  {#await templates}
    <p>Loading templates…</p>
  {:then list}
    {#if list.templates.length === 0}
      <p>The library has no templates yet.</p>
    {:else}
      <ul class="templates">
        {#each list.templates as template (template.name.raw)}
          <li>
            <button type="button" class="link" onclick={() => context.open({ kind: "template", name: template.name })}>
              <Shown label={template.name} />
            </button>
            {#if template.madeByCopy}
              <span class="tag">copy</span>
            {/if}
            {#if template.description}
              <span class="muted"><Shown label={template.description} /></span>
            {/if}
            {#if template.problem !== null}
              <span class="problem">{template.problem}</span>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
